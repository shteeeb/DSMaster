//! Native show/hide of the main window on Linux (for hide-to-tray).
//!
//! * **X11** (`raw` is the X11 window id): hiding withdraws the window (ICCCM unmap plus a
//!   synthetic `UnmapNotify`), so it leaves the taskbar like `ShowWindow(SW_HIDE)` on Windows.
//!   Showing maps, raises and activates it via `_NET_ACTIVE_WINDOW` with the "pager" source,
//!   which WMs honour despite focus-stealing prevention. The per-frame "is it hidden?" query
//!   reuses one connection and a short cache.
//! * **Wayland** (`raw == 0`): a client cannot unmap its own toplevel, so [`hide`] / [`show`]
//!   return `false` and the caller minimizes / activates through GPUI instead.

use std::error::Error;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tracing::{debug, warn};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _, EventMask,
    MapState, PropMode, StackMode, UNMAP_NOTIFY_EVENT, UnmapNotifyEvent,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// How long a hidden/minimized query result is reused.
const STATE_CACHE_TTL: Duration = Duration::from_millis(200);
/// `_NET_ACTIVE_WINDOW` source indication: request from a pager / taskbar / tray.
const SOURCE_PAGER: u32 = 2;

type X11Result<T> = Result<T, Box<dyn Error>>;

/// Last `(window, queried_at, hidden)` answer of [`is_minimized_or_hidden`].
static STATE_CACHE: Mutex<Option<(u32, Instant, bool)>> = Mutex::new(None);

#[inline]
fn x11_window(raw: isize) -> Option<u32> {
    (raw > 0 && raw <= u32::MAX as isize).then_some(raw as u32)
}

/// Gap between the tray flyout and the taskbar / screen edge, in logical pixels.
const FLYOUT_GAP: f32 = 12.0;

/// Places and shows the tray flyout window on X11 next to `anchor` (screen pixels), keeping
/// it above other windows and out of the taskbar/pager. On Wayland (`raw == 0`), positioning
/// is handled via `zwlr_layer_shell_v1` in GPUI instead, so this returns `false`.
pub fn place_flyout(raw: isize, anchor: (i32, i32), w: f32, h: f32, _border_rgb: u32) -> bool {
    let Some(win) = x11_window(raw) else {
        return false;
    };
    match with_short_connection(|conn| place_x11_flyout(conn, win, anchor, w, h)) {
        Ok(()) => true,
        Err(e) => {
            warn!(error = %e, "failed to place X11 tray flyout");
            false
        }
    }
}

fn place_x11_flyout(
    conn: &RustConnection,
    win: u32,
    anchor: (i32, i32),
    w: f32,
    h: f32,
) -> X11Result<()> {
    let root = root_of(conn, win)?;
    let screen = conn
        .setup()
        .roots
        .iter()
        .find(|s| s.root == root)
        .or_else(|| conn.setup().roots.first())
        .ok_or("X11 screen missing")?;

    // Compute work area of the monitor containing `anchor`.
    let mut mon = (0i32, 0i32, i32::from(screen.width_in_pixels), i32::from(screen.height_in_pixels));
    if let Ok(Ok(r)) = conn.randr_get_monitors(root, true).map(|c| c.reply()) {
        let hit = r
            .monitors
            .iter()
            .find(|m| {
                let (mx, my, mw, mh) = (i32::from(m.x), i32::from(m.y), i32::from(m.width), i32::from(m.height));
                anchor.0 >= mx && anchor.0 < mx + mw && anchor.1 >= my && anchor.1 < my + mh
            })
            .or_else(|| r.monitors.iter().find(|m| m.primary))
            .or_else(|| r.monitors.first());
        if let Some(m) = hit && m.width > 0 && m.height > 0 {
            mon = (i32::from(m.x), i32::from(m.y), i32::from(m.width), i32::from(m.height));
        }
    }
    let work = if let Ok(atom) = intern(conn, b"_NET_WORKAREA")
        && let Ok(Ok(rep)) = conn
            .get_property(false, root, atom, AtomEnum::CARDINAL, 0, 4)
            .map(|c| c.reply())
        && let Some(vals) = rep.value32()
    {
        let v: Vec<u32> = vals.collect();
        if v.len() >= 4 && v[2] > 0 && v[3] > 0 {
            let (wx, wy, ww, wh) = (v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32);
            let x = mon.0.max(wx);
            let y = mon.1.max(wy);
            let r = (mon.0 + mon.2).min(wx + ww);
            let b = (mon.1 + mon.3).min(wy + wh);
            if r - x >= mon.2 / 2 && b - y >= mon.3 / 2 {
                (x, y, r - x, b - y)
            } else {
                mon
            }
        } else {
            mon
        }
    } else {
        mon
    };

    let scale = conn
        .get_property(false, root, AtomEnum::RESOURCE_MANAGER, AtomEnum::STRING, 0, 1 << 16)
        .ok()
        .and_then(|c| c.reply().ok())
        .and_then(|r| {
            std::str::from_utf8(&r.value).ok()?.lines().find_map(|line| {
                let (k, v) = line.split_once(':')?;
                (k.trim() == "Xft.dpi").then(|| v.trim().parse::<f32>().ok())?
            })
        })
        .filter(|d| d.is_finite() && *d > 0.0)
        .map_or(1.0, |d| (d / 96.0).clamp(1.0, 4.0));

    let pw = (w * scale).round().max(1.0) as i32;
    let ph = (h * scale).round().max(1.0) as i32;
    let gap = (FLYOUT_GAP * scale).round() as i32;

    let min_x = work.0 + gap;
    let max_x = (work.0 + work.2 - pw - gap).max(min_x);
    let x = if anchor.0 > 0 || anchor.1 > 0 {
        (anchor.0 - pw / 2).clamp(min_x, max_x)
    } else {
        max_x
    };
    let y = if anchor.1 > work.1 + work.3 / 2 || (anchor.0 == 0 && anchor.1 == 0) {
        (work.1 + work.3 - ph - gap).max(work.1 + gap)
    } else {
        work.1 + gap
    };

    let net_wm_window_type = intern(conn, b"_NET_WM_WINDOW_TYPE")?;
    let popup_type = intern(conn, b"_NET_WM_WINDOW_TYPE_POPUP_MENU")?;
    conn.change_property32(
        PropMode::REPLACE,
        win,
        net_wm_window_type,
        AtomEnum::ATOM,
        &[popup_type],
    )?;
    let net_wm_state = intern(conn, b"_NET_WM_STATE")?;
    let above = intern(conn, b"_NET_WM_STATE_ABOVE")?;
    let skip_taskbar = intern(conn, b"_NET_WM_STATE_SKIP_TASKBAR")?;
    let skip_pager = intern(conn, b"_NET_WM_STATE_SKIP_PAGER")?;
    conn.change_property32(
        PropMode::REPLACE,
        win,
        net_wm_state,
        AtomEnum::ATOM,
        &[above, skip_taskbar, skip_pager],
    )?;
    conn.configure_window(
        win,
        &ConfigureWindowAux::new()
            .x(x)
            .y(y)
            .width(pw as u32)
            .height(ph as u32)
            .stack_mode(StackMode::ABOVE),
    )?;
    map_and_activate(conn, win)?;
    Ok(())
}

/// Whether a system-tray host (StatusNotifierWatcher) is available to bring a hidden window
/// back. When it is not, hiding falls back to minimizing so the window stays reachable from
/// the taskbar / dock.
pub fn tray_host_available() -> bool {
    crate::tray::tray_host_available()
}

/// Whether the window is withdrawn/unmapped or iconified (`_NET_WM_STATE_HIDDEN`).
/// Always `false` on Wayland, where the caller tracks hide-to-tray state itself.
pub fn is_minimized_or_hidden(raw: isize) -> bool {
    let Some(win) = x11_window(raw) else {
        return false;
    };

    let now = Instant::now();
    if let Some((cached_win, at, hidden)) = *STATE_CACHE.lock()
        && cached_win == win
        && now.duration_since(at) < STATE_CACHE_TTL
    {
        return hidden;
    }

    let hidden = query_hidden(win).unwrap_or_else(|e| {
        debug!(error = %e, "X11 window state query failed");
        false
    });
    *STATE_CACHE.lock() = Some((win, now, hidden));
    hidden
}

/// Withdraws the X11 window. Returns `false` when there is no native way to hide the window
/// (Wayland) or the request failed, so the caller can fall back to minimizing.
#[cfg_attr(not(test), allow(dead_code))]
pub fn hide(raw: isize) -> bool {
    let Some(win) = x11_window(raw) else {
        return false;
    };
    invalidate_state_cache();
    match with_short_connection(|conn| withdraw(conn, win)) {
        Ok(()) => true,
        Err(e) => {
            warn!(error = %e, "failed to hide X11 window");
            false
        }
    }
}

/// Maps, raises and activates the X11 window. Returns `false` on Wayland or failure.
pub fn show(raw: isize) -> bool {
    let Some(win) = x11_window(raw) else {
        return false;
    };
    invalidate_state_cache();
    match with_short_connection(|conn| map_and_activate(conn, win)) {
        Ok(()) => true,
        Err(e) => {
            warn!(error = %e, "failed to show X11 window");
            false
        }
    }
}

fn invalidate_state_cache() {
    *STATE_CACHE.lock() = None;
}

fn with_short_connection<R>(f: impl FnOnce(&RustConnection) -> X11Result<R>) -> X11Result<R> {
    let (conn, _screen) = x11rb::connect(None)?;
    let out = f(&conn)?;
    conn.sync()?;
    Ok(out)
}

fn intern(conn: &impl Connection, name: &[u8]) -> X11Result<Atom> {
    Ok(conn.intern_atom(false, name)?.reply()?.atom)
}

fn root_of(conn: &impl Connection, win: u32) -> X11Result<u32> {
    Ok(conn.get_geometry(win)?.reply()?.root)
}

#[cfg_attr(not(test), allow(dead_code))]
fn withdraw(conn: &impl Connection, win: u32) -> X11Result<()> {
    let root = root_of(conn, win)?;
    conn.unmap_window(win)?;
    // ICCCM 4.1.4: a client withdrawing its window also sends a synthetic UnmapNotify to the
    // root so reparenting window managers drop it from their taskbar immediately.
    let ev = UnmapNotifyEvent {
        response_type: UNMAP_NOTIFY_EVENT,
        sequence: 0,
        event: root,
        window: win,
        from_configure: false,
    };
    conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    )?;
    Ok(())
}

fn map_and_activate(conn: &impl Connection, win: u32) -> X11Result<()> {
    let root = root_of(conn, win)?;
    conn.map_window(win)?;
    conn.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))?;
    let net_active = intern(conn, b"_NET_ACTIVE_WINDOW")?;
    let ev = ClientMessageEvent::new(
        32,
        win,
        net_active,
        [SOURCE_PAGER, x11rb::CURRENT_TIME, 0, 0, 0],
    );
    conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        ev,
    )?;
    Ok(())
}

/// Finds this process's top-level X11 window with the given `WM_CLASS` (GPUI's `app_id`),
/// preferring one titled `title`. Called once at startup, after GPUI has mapped the window.
/// Returns `0` (minimize instead of hide, like Wayland) when nothing matches.
pub fn find_own_x11_window(app_id: &str, title: &str) -> isize {
    match with_short_connection(|conn| search_own_window(conn, app_id, title)) {
        Ok(Some(win)) => {
            debug!(window = format_args!("{win:#x}"), "found main X11 window");
            win as isize
        }
        Ok(None) => {
            warn!("main X11 window not found; hide-to-tray will minimize instead");
            0
        }
        Err(e) => {
            warn!(error = %e, "X11 window lookup failed; hide-to-tray will minimize instead");
            0
        }
    }
}

fn search_own_window(conn: &impl Connection, app_id: &str, title: &str) -> X11Result<Option<u32>> {
    let pid = std::process::id();
    let net_wm_pid = intern(conn, b"_NET_WM_PID")?;
    let net_wm_name = intern(conn, b"_NET_WM_NAME")?;

    // Top-level candidates: children of each root, plus their children (the client window
    // sits inside the frame once a reparenting window manager has picked it up).
    let mut candidates = Vec::new();
    for screen in &conn.setup().roots {
        let top = conn.query_tree(screen.root)?.reply()?.children;
        let cookies = top
            .iter()
            .map(|&w| conn.query_tree(w))
            .collect::<Result<Vec<_>, _>>()?;
        candidates.extend_from_slice(&top);
        for cookie in cookies {
            // Windows can vanish between the two requests; skip them.
            if let Ok(tree) = cookie.reply() {
                candidates.extend(tree.children);
            }
        }
    }

    let pid_cookies = candidates
        .iter()
        .map(|&w| conn.get_property(false, w, net_wm_pid, AtomEnum::CARDINAL, 0, 1))
        .collect::<Result<Vec<_>, _>>()?;
    let mut fallback = None;
    for (&win, cookie) in candidates.iter().zip(pid_cookies) {
        let Ok(reply) = cookie.reply() else { continue };
        if reply.value32().and_then(|mut v| v.next()) != Some(pid) {
            continue;
        }
        let Ok(Some(class)) = x11rb::properties::WmClass::get(conn, win)?.reply() else {
            continue;
        };
        if class.instance() != app_id.as_bytes() && class.class() != app_id.as_bytes() {
            continue;
        }
        let name = conn
            .get_property(false, win, net_wm_name, AtomEnum::ANY, 0, 256)?
            .reply()
            .ok()
            .map(|r| r.value)
            .filter(|v| !v.is_empty())
            .or_else(|| {
                conn.get_property(false, win, AtomEnum::WM_NAME, AtomEnum::ANY, 0, 256)
                    .ok()?
                    .reply()
                    .ok()
                    .map(|r| r.value)
            })
            .unwrap_or_default();
        if name == title.as_bytes() {
            return Ok(Some(win));
        }
        fallback.get_or_insert(win);
    }
    Ok(fallback)
}

struct QueryConnection {
    conn: RustConnection,
    net_wm_state: Atom,
    net_wm_state_hidden: Atom,
}

fn query_connection() -> Option<&'static QueryConnection> {
    static CONN: OnceLock<Option<QueryConnection>> = OnceLock::new();
    CONN.get_or_init(|| {
        let open = || -> X11Result<QueryConnection> {
            let (conn, _screen) = x11rb::connect(None)?;
            let net_wm_state = intern(&conn, b"_NET_WM_STATE")?;
            let net_wm_state_hidden = intern(&conn, b"_NET_WM_STATE_HIDDEN")?;
            Ok(QueryConnection {
                conn,
                net_wm_state,
                net_wm_state_hidden,
            })
        };
        open()
            .map_err(|e| warn!(error = %e, "cannot open X11 connection for window state queries"))
            .ok()
    })
    .as_ref()
}

fn query_hidden(win: u32) -> X11Result<bool> {
    let Some(q) = query_connection() else {
        return Ok(false);
    };
    let attrs = q.conn.get_window_attributes(win)?.reply()?;
    if attrs.map_state != MapState::VIEWABLE {
        return Ok(true);
    }
    let prop = q
        .conn
        .get_property(false, win, q.net_wm_state, AtomEnum::ATOM, 0, 64)?
        .reply()?;
    Ok(prop
        .value32()
        .is_some_and(|mut atoms| atoms.any(|a| a == q.net_wm_state_hidden)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_and_invalid_ids_have_no_native_window() {
        assert_eq!(x11_window(0), None);
        assert_eq!(x11_window(-5), None);
        assert_eq!(x11_window(u32::MAX as isize + 1), None);
        assert_eq!(x11_window(0x0480_0003), Some(0x0480_0003));
        // No X11 calls are made for Wayland windows.
        assert!(!hide(0));
        assert!(!show(0));
        assert!(!is_minimized_or_hidden(0));
    }

    /// Live round trip against a real X server: `cargo test -- --ignored x11_hide_show`
    /// (needs `DISPLAY`, e.g. XWayland).
    #[test]
    #[ignore = "needs an X11 display"]
    fn x11_hide_show_round_trip() {
        use x11rb::protocol::xproto::{CreateWindowAux, WindowClass};
        use x11rb::wrapper::ConnectionExt as _;

        let (conn, screen_num) = x11rb::connect(None).expect("DISPLAY not reachable");
        let screen = &conn.setup().roots[screen_num];
        let win = conn.generate_id().unwrap();
        conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            win,
            screen.root,
            0,
            0,
            200,
            120,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new().background_pixel(screen.black_pixel),
        )
        .unwrap();
        conn.change_property8(
            x11rb::protocol::xproto::PropMode::REPLACE,
            win,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"dsmaster-native-window-test",
        )
        .unwrap();
        conn.map_window(win).unwrap();
        conn.sync().unwrap();

        let raw = win as isize;
        let wait_for = |want_hidden: bool| {
            for _ in 0..40 {
                invalidate_state_cache();
                if is_minimized_or_hidden(raw) == want_hidden {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            false
        };

        assert!(wait_for(false), "window never became visible");
        assert!(hide(raw));
        assert!(wait_for(true), "window still visible after hide");
        assert!(show(raw));
        assert!(wait_for(false), "window still hidden after show");

        conn.destroy_window(win).unwrap();
        conn.sync().unwrap();
    }
}
