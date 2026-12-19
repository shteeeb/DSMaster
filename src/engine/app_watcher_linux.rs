//! Linux foreground application watcher, running-app picker, and desktop icon lookup.
//!
//! * **Active app tracking:** watches X11/XWayland `_NET_ACTIVE_WINDOW` (which covers X11
//!   desktops and Proton/Wine games running under XWayland) and, on Wayland compositors
//!   advertising `zwlr_foreign_toplevel_management_v1` (Sway, Hyprland, River, Wayfire,
//!   COSMIC, ...), also tracks native Wayland toplevel activation.
//! * **Running-app picker (`running_apps`):** combines X11/XWayland `_NET_CLIENT_LIST`,
//!   live Wayland toplevels, and active user processes matched against XDG `.desktop`
//!   applications or Wine/Proton `.exe` processes (covering KDE Plasma and GNOME Wayland).
//! * **App icons (`exe_icon`):** resolves XDG `.desktop` `Icon=` entries from standard icon
//!   themes (`.svg` via `resvg`, `.png` via `image`) into 32×32 BGRA pixels.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, bounded};
use parking_lot::Mutex;
use tracing::{debug, info};
use wayland_client::backend::ObjectId;
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection as WlConnection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1, zwlr_foreign_toplevel_manager_v1,
};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, Window,
};
use x11rb::rust_connection::RustConnection;

use crate::hid::linux_sys::{poll_fds, pollfd};

/// Delay between reconnection attempts when the X server is unavailable or went away.
const RECONNECT_INTERVAL: Duration = Duration::from_secs(30);

/// Full paths of executables seen this session (focused, listed, or browsed), keyed by
/// lowercase executable name, so linked games can display their desktop icons.
static KNOWN_PATHS: LazyLock<Mutex<HashMap<String, PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Open native Wayland toplevels reported by `zwlr_foreign_toplevel_management_v1`.
static WAYLAND_TOPLEVELS: LazyLock<Mutex<Vec<RunningApp>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

pub struct ForegroundAppWatcher {
    rx: Receiver<String>,
    // Kept alive so the receiver never reports "disconnected" (the manager selects on it).
    _tx: Sender<String>,
    workers: Vec<(UnixStream, JoinHandle<()>)>,
}

impl ForegroundAppWatcher {
    pub fn start() -> Self {
        let (tx, rx) = bounded::<String>(16);
        let mut workers = Vec::new();
        let has_display = std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty());
        let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|d| !d.is_empty());

        if has_display {
            match Self::spawn("ds-fg-watcher", tx.clone(), watcher_thread) {
                Ok(w) => workers.push(w),
                Err(error) => {
                    info!(%error, "Could not start X11 foreground-app watcher");
                }
            }
        }
        if has_wayland {
            match Self::spawn("ds-fg-watcher-wl", tx.clone(), wayland_watcher_thread) {
                Ok(w) => workers.push(w),
                Err(error) => {
                    debug!(%error, "Could not start Wayland foreground-app watcher");
                }
            }
        }
        if !has_display && !has_wayland {
            info!("No X11 or Wayland display. Automatic per-app profile switching is unavailable.");
        }
        Self {
            rx,
            _tx: tx,
            workers,
        }
    }

    fn spawn(
        name: &str,
        tx: Sender<String>,
        entry: fn(&Sender<String>, &UnixStream),
    ) -> io::Result<(UnixStream, JoinHandle<()>)> {
        // Closing our end wakes the worker both in poll and in the reconnect delay.
        let (stop, worker_stop) = UnixStream::pair()?;
        worker_stop.set_read_timeout(Some(RECONNECT_INTERVAL))?;
        let handle = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || entry(&tx, &worker_stop))?;
        Ok((stop, handle))
    }

    #[inline]
    pub fn receiver(&self) -> &Receiver<String> {
        &self.rx
    }
}

impl Drop for ForegroundAppWatcher {
    fn drop(&mut self) {
        let workers = std::mem::take(&mut self.workers);
        // Drop all stop sockets first so workers wake in parallel, then join them.
        let handles: Vec<JoinHandle<()>> = workers
            .into_iter()
            .map(|(stop, handle)| {
                drop(stop);
                handle
            })
            .collect();
        for handle in handles {
            let _ = handle.join();
        }
        WAYLAND_TOPLEVELS.lock().clear();
    }
}

/// Waits for the stop socket to close or for its reconnect timeout to elapse.
/// The socket read also backs off when polling the X connection itself failed.
fn wait_for_stop(mut stop: &UnixStream) -> bool {
    loop {
        let Err(error) = stop.read(&mut [0]) else {
            return true;
        };
        match error.kind() {
            io::ErrorKind::Interrupted => continue,
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => return false,
            _ => return true,
        }
    }
}

enum RunEnd {
    Stopped,
    Disconnected,
}

fn watcher_thread(tx: &Sender<String>, stop: &UnixStream) {
    let mut last: Option<String> = None;
    let mut logged_failure = false;
    loop {
        match X11Session::connect() {
            Ok(session) => {
                debug!("Foreground-app watcher connected to X11");
                logged_failure = false;
                match session.run(tx, stop, &mut last) {
                    RunEnd::Stopped => return,
                    RunEnd::Disconnected => {
                        debug!("Foreground-app watcher lost its X11 connection; will retry");
                    }
                }
            }
            Err(e) => {
                if !logged_failure {
                    logged_failure = true;
                    info!(
                        error = %e,
                        "Cannot connect to the X11/XWayland display; automatic per-app profile \
                         switching is paused and retried periodically"
                    );
                }
            }
        }
        if wait_for_stop(stop) {
            return;
        }
    }
}

struct X11Session {
    conn: RustConnection,
    root: Window,
    net_active_window: Atom,
    net_wm_pid: Atom,
}

type BoxError = Box<dyn std::error::Error + Send + Sync>;

impl X11Session {
    fn connect() -> Result<Self, BoxError> {
        let (conn, screen) = x11rb::connect(None)?;
        let root = conn
            .setup()
            .roots
            .get(screen)
            .ok_or("invalid X11 screen")?
            .root;
        Self::watching(conn, root)
    }

    /// Watches `_NET_ACTIVE_WINDOW` on `root` (the screen's root window; tests use their own
    /// unmapped window so the real desktop state is never touched).
    fn watching(conn: RustConnection, root: Window) -> Result<Self, BoxError> {
        let net_active_window = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?;
        let net_wm_pid = conn.intern_atom(false, b"_NET_WM_PID")?;
        let net_active_window = net_active_window.reply()?.atom;
        let net_wm_pid = net_wm_pid.reply()?.atom;
        conn.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )?
        .check()?;
        Ok(Self {
            conn,
            root,
            net_active_window,
            net_wm_pid,
        })
    }

    fn run(&self, tx: &Sender<String>, stop: &UnixStream, last: &mut Option<String>) -> RunEnd {
        let mut emit = |active: Active| match active {
            Active::App(name) if last.as_deref() != Some(name.as_str()) => {
                debug!(exe = %name, "Foreground app changed");
                let _ = tx.try_send(name.clone());
                *last = Some(name);
            }
            // Focus left X11 (e.g. to a native Wayland window): report the next X11 app again
            // even if it is the same one, like Windows does on every foreground change.
            Active::NoWindow => *last = None,
            Active::App(_) | Active::Unknown => {}
        };

        match self.active_app() {
            Ok(active) => emit(active),
            Err(_) => return RunEnd::Disconnected,
        }

        let mut fds = [
            pollfd(stop.as_raw_fd(), libc::POLLIN),
            pollfd(self.conn.stream().as_raw_fd(), libc::POLLIN),
        ];
        loop {
            // Drain everything x11rb has already buffered before sleeping on the socket.
            let mut active_changed = false;
            loop {
                match self.conn.poll_for_event() {
                    Ok(Some(Event::PropertyNotify(ev)))
                        if ev.window == self.root && ev.atom == self.net_active_window =>
                    {
                        active_changed = true;
                    }
                    Ok(Some(_)) => {}
                    Ok(None) => break,
                    Err(_) => return RunEnd::Disconnected,
                }
            }
            if active_changed {
                match self.active_app() {
                    Ok(active) => emit(active),
                    Err(_) => return RunEnd::Disconnected,
                }
                // Replies may have pulled further events into x11rb's buffer.
                continue;
            }
            if self.conn.flush().is_err() {
                return RunEnd::Disconnected;
            }
            match poll_fds(&mut fds, None) {
                Ok(_) if fds[0].revents != 0 => return RunEnd::Stopped,
                Ok(_) if fds[1].revents & libc::POLLIN != 0 => {}
                _ => return RunEnd::Disconnected,
            }
        }
    }

    /// Resolves the focused window's process name.
    fn active_app(&self) -> Result<Active, BoxError> {
        let reply = self
            .conn
            .get_property(
                false,
                self.root,
                self.net_active_window,
                AtomEnum::WINDOW,
                0,
                1,
            )?
            .reply()?;
        let Some(window) = reply
            .value32()
            .and_then(|mut v| v.next())
            .filter(|&w| w != 0)
        else {
            return Ok(Active::NoWindow);
        };

        let pid_cookie =
            self.conn
                .get_property(false, window, self.net_wm_pid, AtomEnum::CARDINAL, 0, 1)?;
        let class_cookie =
            self.conn
                .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?;
        // A window destroyed in the meantime yields BadWindow: not a connection failure.
        let pid = pid_cookie
            .reply()
            .ok()
            .and_then(|r| r.value32().and_then(|mut v| v.next()))
            .filter(|&p| p > 0);
        let class = class_cookie.reply().ok().map(|r| r.value);

        let by_pid = pid.and_then(|pid| {
            if let Ok(exe_path) = fs::read_link(Path::new("/proc").join(pid.to_string()).join("exe")) {
                let _ = remember_exe_path(&exe_path);
            }
            process_name(Path::new("/proc"), pid)
        });
        Ok(by_pid
            .or_else(|| class.as_deref().and_then(name_from_wm_class))
            .map_or(Active::Unknown, Active::App))
    }
}

/// What currently has X11 input focus.
#[derive(Debug, PartialEq, Eq)]
enum Active {
    /// No X11 window is active (e.g. a native Wayland window has focus).
    NoWindow,
    /// An X11 window that cannot be attributed to a process.
    Unknown,
    App(String),
}

/// Resolves a process to the name used for profile links, reading `<proc_root>/<pid>/…`.
fn process_name(proc_root: &Path, pid: u32) -> Option<String> {
    let dir = proc_root.join(pid.to_string());
    let cmdline = fs::read(dir.join("cmdline")).ok();
    let exe = fs::read_link(dir.join("exe")).ok();
    let comm = fs::read_to_string(dir.join("comm")).ok();
    name_from_proc_parts(cmdline.as_deref(), exe.as_deref(), comm.as_deref())
}

/// Picks the executable name from `/proc` data, in order of preference:
/// 1. argv\[0\] when it looks like a Windows path (Wine/Proton rewrite it to the `.exe` path),
/// 2. the basename of the `exe` link,
/// 3. `comm`.
fn name_from_proc_parts(
    cmdline: Option<&[u8]>,
    exe: Option<&Path>,
    comm: Option<&str>,
) -> Option<String> {
    let argv0 = cmdline
        .and_then(|c| c.split(|&b| b == 0).next())
        .map(String::from_utf8_lossy)
        .filter(|a| !a.is_empty());
    if let Some(argv0) = argv0
        && looks_like_windows_exe(&argv0)
        && let Some(base) = windows_basename(&argv0)
    {
        return Some(base.to_lowercase());
    }

    if let Some(base) = exe.and_then(Path::file_name).map(OsStr::as_bytes) {
        let base = String::from_utf8_lossy(base);
        let base = base.strip_suffix(" (deleted)").unwrap_or(&base);
        if !base.is_empty() {
            return Some(base.to_lowercase());
        }
    }

    comm.map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_lowercase)
}

/// Wine sets argv\[0\] to the Windows image path (`C:\…\game.exe`, `Z:\home\…\game.exe`).
fn looks_like_windows_exe(argv0: &str) -> bool {
    let b = argv0.as_bytes();
    let drive =
        b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
    drive || argv0.contains('\\') || argv0.to_ascii_lowercase().ends_with(".exe")
}

/// Basename splitting on both `\` and `/`.
fn windows_basename(path: &str) -> Option<&str> {
    path.rsplit(['\\', '/'])
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Fallback when the PID is unknown or not visible (e.g. sandboxed PID namespace): Wine sets
/// the `WM_CLASS` instance name to the `.exe` name. Other toolkits are not trusted here.
fn name_from_wm_class(raw: &[u8]) -> Option<String> {
    raw.split(|&b| b == 0)
        .map(String::from_utf8_lossy)
        .find(|s| s.to_ascii_lowercase().ends_with(".exe"))
        .and_then(|s| windows_basename(&s).map(str::to_lowercase))
}

// ---------------------------------------------------------------------------
// Wayland foreign-toplevel watcher (wlroots compositors: Sway, Hyprland, ...)
// ---------------------------------------------------------------------------

/// Normalizes a Wayland `app_id` into the lowercase executable / profile-link key.
///
/// Strips `.desktop` suffix and reverse-DNS prefixes (e.g. `org.mozilla.firefox` → `firefox`,
/// `com.valvesoftware.Steam` → `steam`), while preserving Windows `.exe` names and
/// Steam game IDs (`steam_app_1245620`).
fn normalize_wayland_app_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let s = trimmed
        .strip_suffix(".desktop")
        .or_else(|| trimmed.strip_suffix(".DESKTOP"))
        .unwrap_or(trimmed);
    let lower = s.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        return windows_basename(&lower).map(str::to_owned);
    }
    // If this matches a `.desktop` entry, prefer its actual executable basename so it aligns
    // with X11/process links (e.g. `org.kde.konsole` → `konsole`).
    if let Some(exe) = desktop_index().exe_for_desktop_id(&lower) {
        return Some(exe.to_owned());
    }
    let parts: Vec<&str> = lower.split('.').collect();
    if parts.len() >= 3
        && matches!(
            parts[0],
            "org" | "com" | "io" | "net" | "dev" | "app" | "me" | "uk" | "de" | "fr" | "eu" | "edu"
        )
    {
        return parts
            .last()
            .copied()
            .filter(|p| !p.is_empty())
            .map(str::to_owned);
    }
    Some(lower)
}

#[derive(Default)]
struct WlToplevelInfo {
    app_id: String,
    title: String,
    activated: bool,
}

struct WlWatcherState {
    manager: Option<zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1>,
    toplevels: HashMap<ObjectId, WlToplevelInfo>,
    tx: Sender<String>,
    last_emitted: Option<String>,
    finished: bool,
}

impl WlWatcherState {
    fn sync_snapshot(&self) {
        let mut apps = Vec::new();
        for info in self.toplevels.values() {
            let Some(exe) = normalize_wayland_app_id(&info.app_id) else {
                continue;
            };
            if exe == "dsmaster" {
                continue;
            }
            let title = if info.title.trim().is_empty() {
                exe.clone()
            } else {
                info.title.trim().to_owned()
            };
            apps.push(RunningApp { exe, title });
        }
        *WAYLAND_TOPLEVELS.lock() = apps;
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for WlWatcherState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &WlConnection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
            && interface == "zwlr_foreign_toplevel_manager_v1"
        {
            state.manager = Some(registry.bind(name, version.min(3), qh, ()));
        }
    }
}

impl Dispatch<zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1, ()>
    for WlWatcherState
{
    fn event(
        state: &mut Self,
        _: &zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } => {
                state.toplevels.insert(toplevel.id(), WlToplevelInfo::default());
            }
            zwlr_foreign_toplevel_manager_v1::Event::Finished => {
                state.finished = true;
            }
            _ => {}
        }
    }

    event_created_child!(WlWatcherState, zwlr_foreign_toplevel_manager_v1::ZwlrForeignToplevelManagerV1, [
        zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1, ()> for WlWatcherState {
    fn event(
        state: &mut Self,
        handle: &zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &WlConnection,
        _: &QueueHandle<Self>,
    ) {
        let id = handle.id();
        match event {
            zwlr_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                state.toplevels.entry(id).or_default().app_id = app_id;
            }
            zwlr_foreign_toplevel_handle_v1::Event::Title { title } => {
                state.toplevels.entry(id).or_default().title = title;
            }
            zwlr_foreign_toplevel_handle_v1::Event::State { state: raw } => {
                let activated = raw
                    .chunks_exact(4)
                    .any(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]]) == 2);
                state.toplevels.entry(id).or_default().activated = activated;
            }
            zwlr_foreign_toplevel_handle_v1::Event::Done => {
                state.sync_snapshot();
                if let Some(info) = state.toplevels.get(&id)
                    && info.activated
                    && let Some(exe) = normalize_wayland_app_id(&info.app_id)
                    && state.last_emitted.as_deref() != Some(exe.as_str())
                {
                    debug!(exe = %exe, "Wayland foreground app changed");
                    let _ = state.tx.try_send(exe.clone());
                    state.last_emitted = Some(exe);
                }
            }
            zwlr_foreign_toplevel_handle_v1::Event::Closed => {
                state.toplevels.remove(&id);
                handle.destroy();
                state.sync_snapshot();
            }
            _ => {}
        }
    }
}

fn wayland_watcher_thread(tx: &Sender<String>, stop: &UnixStream) {
    let Ok(conn) = WlConnection::connect_to_env() else {
        debug!("Wayland foreground-app watcher could not connect");
        return;
    };
    let mut queue = conn.new_event_queue::<WlWatcherState>();
    let qh = queue.handle();
    let _registry = conn.display().get_registry(&qh, ());

    let mut state = WlWatcherState {
        manager: None,
        toplevels: HashMap::new(),
        tx: tx.clone(),
        last_emitted: None,
        finished: false,
    };
    if queue.roundtrip(&mut state).is_err() {
        return;
    }
    if state.manager.is_none() {
        debug!(
            "Compositor does not advertise zwlr_foreign_toplevel_management_v1; \
             native Wayland focus tracking unavailable (XWayland tracking still active)"
        );
        return;
    }
    debug!("Foreground-app watcher connected to Wayland foreign-toplevel manager");
    let _ = queue.roundtrip(&mut state);

    while !state.finished {
        if queue.dispatch_pending(&mut state).is_err() {
            break;
        }
        if conn.flush().is_err() {
            break;
        }
        let Some(guard) = conn.prepare_read() else {
            continue;
        };
        let mut fds = [
            pollfd(stop.as_raw_fd(), libc::POLLIN),
            pollfd(guard.connection_fd().as_raw_fd(), libc::POLLIN),
        ];
        match poll_fds(&mut fds, None) {
            Ok(_) if fds[0].revents != 0 => {
                drop(guard);
                break;
            }
            Ok(_) if fds[1].revents & libc::POLLIN != 0 => {
                if guard.read().is_err() {
                    break;
                }
            }
            _ => {
                drop(guard);
                break;
            }
        }
    }
    if let Some(mgr) = state.manager.take() {
        mgr.stop();
        let _ = conn.flush();
    }
    WAYLAND_TOPLEVELS.lock().clear();
}

// ---------------------------------------------------------------------------
// XDG .desktop entry & icon resolution
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct DesktopAppInfo {
    name: String,
    icon: Option<String>,
    desktop_path: PathBuf,
    exec_exe: Option<String>,
}

#[derive(Default)]
struct DesktopIndex {
    /// Lowercase executable basename -> desktop app metadata.
    by_exe: HashMap<String, DesktopAppInfo>,
    /// Lowercase desktop file stem (e.g. `org.mozilla.firefox`) -> desktop app metadata.
    by_id: HashMap<String, DesktopAppInfo>,
}

impl DesktopIndex {
    fn exe_for_desktop_id(&self, id: &str) -> Option<&str> {
        self.by_id.get(id)?.exec_exe.as_deref()
    }

    fn lookup(&self, key: &str) -> Option<&DesktopAppInfo> {
        let lower = key.to_ascii_lowercase();
        self.by_exe
            .get(&lower)
            .or_else(|| self.by_id.get(&lower))
            .or_else(|| {
                let stem = lower.strip_suffix(".desktop")?;
                self.by_id.get(stem).or_else(|| self.by_exe.get(stem))
            })
    }
}

fn desktop_index() -> &'static DesktopIndex {
    static INDEX: LazyLock<DesktopIndex> = LazyLock::new(build_desktop_index);
    &INDEX
}

fn xdg_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        dirs.push(home);
    } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        dirs.push(home.join(".local/share"));
        dirs.push(home.join(".local/share/flatpak/exports/share"));
    }
    let sys = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    for part in sys.split(':').filter(|p| !p.is_empty()) {
        dirs.push(PathBuf::from(part));
    }
    for extra in [
        "/var/lib/flatpak/exports/share",
        "/var/lib/snapd/desktop",
    ] {
        let p = PathBuf::from(extra);
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    dirs
}

/// Extracts the primary executable basename from a `.desktop` `Exec=` line, skipping
/// leading `env KEY=VAL` wrappers and quotes.
fn exec_basename_from_desktop(exec: &str) -> Option<String> {
    let mut tokens = exec.split_whitespace();
    while let Some(raw) = tokens.next() {
        let tok = raw.trim_matches(['"', '\'']);
        if tok.is_empty() || tok.starts_with('%') {
            continue;
        }
        let base = Path::new(tok)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(tok);
        if base == "env" || tok.contains('=') {
            continue;
        }
        if base == "flatpak" {
            // `flatpak run com.example.App` → use the app id's last segment if present.
            for arg in tokens {
                if !arg.starts_with('-') && arg != "run" && arg.contains('.') {
                    return arg
                        .rsplit('.')
                        .next()
                        .filter(|s| !s.is_empty())
                        .map(str::to_ascii_lowercase);
                }
            }
            return None;
        }
        return Some(base.to_ascii_lowercase());
    }
    None
}

fn parse_desktop_entry(contents: &str, path: &Path) -> Option<DesktopAppInfo> {
    let mut in_entry = false;
    let mut is_app = false;
    let mut no_display = false;
    let mut hidden = false;
    let mut name: Option<String> = None;
    let mut icon: Option<String> = None;
    let mut exec: Option<String> = None;

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "Type" => is_app = val == "Application",
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "Name" if name.is_none() => name = Some(val.to_owned()),
            "Icon" if icon.is_none() && !val.is_empty() => icon = Some(val.to_owned()),
            "Exec" if exec.is_none() && !val.is_empty() => exec = Some(val.to_owned()),
            _ => {}
        }
    }

    if !is_app || no_display || hidden {
        return None;
    }
    let name = name?;
    let exec_exe = exec.as_deref().and_then(exec_basename_from_desktop);
    Some(DesktopAppInfo {
        name,
        icon,
        desktop_path: path.to_path_buf(),
        exec_exe,
    })
}

fn build_desktop_index() -> DesktopIndex {
    let mut index = DesktopIndex::default();
    for data_dir in xdg_data_dirs() {
        let app_dir = data_dir.join("applications");
        let Ok(entries) = fs::read_dir(&app_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(contents) = fs::read_to_string(&path) else {
                continue;
            };
            let Some(info) = parse_desktop_entry(&contents, &path) else {
                continue;
            };
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                index
                    .by_id
                    .entry(stem.to_ascii_lowercase())
                    .or_insert_with(|| info.clone());
            }
            if let Some(exe) = &info.exec_exe {
                index.by_exe.entry(exe.clone()).or_insert(info);
            }
        }
    }
    index
}

fn find_icon_file(icon_name: &str) -> Option<PathBuf> {
    let as_path = Path::new(icon_name);
    if as_path.is_absolute() && as_path.is_file() {
        return Some(as_path.to_path_buf());
    }
    let stem = icon_name
        .strip_suffix(".svg")
        .or_else(|| icon_name.strip_suffix(".png"))
        .unwrap_or(icon_name);

    let themes = ["hicolor", "breeze", "breeze-dark", "Adwaita", "Papirus"];
    let sizes = [
        "48x48", "64x64", "32x32", "128x128", "scalable", "256x256", "24x24",
    ];
    let categories = ["apps", "games", "categories", "mimetypes"];

    for data_dir in xdg_data_dirs() {
        let icons_dir = data_dir.join("icons");
        for theme in themes {
            let theme_dir = icons_dir.join(theme);
            if !theme_dir.is_dir() {
                continue;
            }
            for size in sizes {
                for cat in categories {
                    let dir = theme_dir.join(size).join(cat);
                    for ext in ["svg", "png"] {
                        let candidate = dir.join(format!("{stem}.{ext}"));
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
            // Breeze also uses `apps/48/<name>.svg`.
            for cat in ["apps", "games"] {
                for size in ["48", "64", "32"] {
                    let dir = theme_dir.join(cat).join(size);
                    for ext in ["svg", "png"] {
                        let candidate = dir.join(format!("{stem}.{ext}"));
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
        let pixmaps = data_dir.join("pixmaps");
        for ext in ["svg", "png"] {
            let candidate = pixmaps.join(format!("{stem}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    for ext in ["svg", "png"] {
        let candidate = Path::new("/usr/share/pixmaps").join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn load_icon_bgra(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    const ICON_SIZE: u32 = 32;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if ext.as_deref() == Some("svg") {
        let data = fs::read(path).ok()?;
        let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default()).ok()?;
        let mut pixmap = tiny_skia::Pixmap::new(ICON_SIZE, ICON_SIZE)?;
        let ts = tree.size();
        let scale = (ICON_SIZE as f32 / ts.width().max(1.0))
            .min(ICON_SIZE as f32 / ts.height().max(1.0));
        let tx = (ICON_SIZE as f32 - ts.width() * scale) * 0.5;
        let ty = (ICON_SIZE as f32 - ts.height() * scale) * 0.5;
        let tf = tiny_skia::Transform::from_scale(scale, scale).post_translate(tx, ty);
        resvg::render(&tree, tf, &mut pixmap.as_mut());
        // GPUI `RenderImage` expects BGRA bytes.
        let bgra: Vec<u8> = pixmap
            .pixels()
            .iter()
            .flat_map(|px| {
                let c = px.demultiply();
                [c.blue(), c.green(), c.red(), c.alpha()]
            })
            .collect();
        return Some((ICON_SIZE, ICON_SIZE, bgra));
    }

    let img = image::open(path).ok()?;
    let resized = img
        .resize_exact(ICON_SIZE, ICON_SIZE, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let bgra: Vec<u8> = resized
        .chunks_exact(4)
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect();
    Some((ICON_SIZE, ICON_SIZE, bgra))
}

// ---------------------------------------------------------------------------
// Running-app picker (X11/XWayland + Wayland toplevels + /proc desktop/Wine scan)
// ---------------------------------------------------------------------------

/// An app with a window on the desktop, for picking games to link to a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningApp {
    pub exe: String,
    pub title: String,
}

const IGNORED_WINE_EXES: &[&str] = &[
    "services.exe",
    "winedevice.exe",
    "plugplay.exe",
    "svchost.exe",
    "rpcss.exe",
    "explorer.exe",
    "conhost.exe",
    "tabtip.exe",
    "start.exe",
    "wineboot.exe",
    "wineserver",
    "steam.exe",
    "steamwebhelper.exe",
    "steamerrorreporter.exe",
    "gameoverlayui.exe",
    "crashhandler.exe",
];

fn x11_running_apps() -> Vec<RunningApp> {
    let Ok((conn, screen_num)) = x11rb::connect(None) else {
        return Vec::new();
    };
    let Some(root) = conn.setup().roots.get(screen_num).map(|s| s.root) else {
        return Vec::new();
    };
    let intern = |name: &[u8]| -> Option<Atom> {
        conn.intern_atom(false, name).ok()?.reply().ok().map(|r| r.atom)
    };
    let (Some(client_list), Some(net_wm_pid), Some(net_wm_name), Some(net_wm_window_type)) = (
        intern(b"_NET_CLIENT_LIST"),
        intern(b"_NET_WM_PID"),
        intern(b"_NET_WM_NAME"),
        intern(b"_NET_WM_WINDOW_TYPE"),
    ) else {
        return Vec::new();
    };
    let ignored_types: HashSet<Atom> = [
        b"_NET_WM_WINDOW_TYPE_DOCK".as_slice(),
        b"_NET_WM_WINDOW_TYPE_DESKTOP",
        b"_NET_WM_WINDOW_TYPE_SPLASH",
        b"_NET_WM_WINDOW_TYPE_NOTIFICATION",
        b"_NET_WM_WINDOW_TYPE_TOOLTIP",
    ]
    .into_iter()
    .filter_map(intern)
    .collect();

    let Some(reply) = conn
        .get_property(false, root, client_list, AtomEnum::WINDOW, 0, 1024)
        .ok()
        .and_then(|c| c.reply().ok())
    else {
        return Vec::new();
    };
    let Some(windows) = reply.value32() else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for win in windows {
        if let Ok(Ok(tr)) = conn
            .get_property(false, win, net_wm_window_type, AtomEnum::ATOM, 0, 8)
            .map(|c| c.reply())
            && tr
                .value32()
                .is_some_and(|mut v| v.any(|a| ignored_types.contains(&a)))
        {
            continue;
        }
        let pid = conn
            .get_property(false, win, net_wm_pid, AtomEnum::CARDINAL, 0, 1)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().and_then(|mut v| v.next()))
            .filter(|&p| p > 0);
        let class = conn
            .get_property(false, win, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.value);
        let exe = pid
            .and_then(|p| {
                if let Ok(ep) = fs::read_link(Path::new("/proc").join(p.to_string()).join("exe")) {
                    let _ = remember_exe_path(&ep);
                }
                process_name(Path::new("/proc"), p)
            })
            .or_else(|| class.as_deref().and_then(name_from_wm_class));
        let Some(exe) = exe else {
            continue;
        };
        if exe == "dsmaster" {
            continue;
        }
        let title_bytes = conn
            .get_property(false, win, net_wm_name, AtomEnum::ANY, 0, 256)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.value)
            .filter(|v| !v.is_empty())
            .or_else(|| {
                conn.get_property(false, win, AtomEnum::WM_NAME, AtomEnum::ANY, 0, 256)
                    .ok()
                    .and_then(|c| c.reply().ok())
                    .map(|r| r.value)
            })
            .unwrap_or_default();
        let title = String::from_utf8_lossy(&title_bytes).trim().to_owned();
        let title = if title.is_empty() {
            desktop_index()
                .lookup(&exe)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| exe.clone())
        } else {
            title
        };
        out.push(RunningApp { exe, title });
    }
    out
}

fn proc_desktop_and_wine_apps() -> Vec<RunningApp> {
    let my_uid = unsafe { libc::geteuid() };
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    let index = desktop_index();
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid_str) = name.to_str() else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue;
        }
        let dir = entry.path();
        let Ok(meta) = fs::metadata(&dir) else {
            continue;
        };
        if meta.uid() != my_uid {
            continue;
        }
        let cmdline = fs::read(dir.join("cmdline")).ok();
        let exe_link = fs::read_link(dir.join("exe")).ok();
        let Some(exe) = name_from_proc_parts(cmdline.as_deref(), exe_link.as_deref(), None) else {
            continue;
        };
        if exe == "dsmaster" || IGNORED_WINE_EXES.contains(&exe.as_str()) {
            continue;
        }
        if exe.ends_with(".exe") {
            let title = exe
                .strip_suffix(".exe")
                .unwrap_or(&exe)
                .to_owned();
            out.push(RunningApp { exe, title });
            continue;
        }
        if let Some(info) = index.lookup(&exe) {
            if let Some(ref ep) = exe_link {
                let _ = remember_exe_path(ep);
            }
            out.push(RunningApp {
                exe,
                title: info.name.clone(),
            });
        }
    }
    out
}

/// Lists running desktop apps and Wine/Proton games for the profile game picker.
pub fn running_apps() -> Vec<RunningApp> {
    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    let mut push_unique = |app: RunningApp| {
        if app.exe == "dsmaster" || app.exe.is_empty() {
            return;
        }
        if seen.insert(app.exe.clone()) {
            apps.push(app);
        }
    };

    // Prefer real window titles from X11/XWayland and Wayland toplevels first, then supplement
    // with user GUI / Wine processes from `/proc` (covers KDE Plasma and GNOME Wayland).
    for app in x11_running_apps() {
        push_unique(app);
    }
    for app in WAYLAND_TOPLEVELS.lock().iter().cloned() {
        push_unique(app);
    }
    for app in proc_desktop_and_wine_apps() {
        push_unique(app);
    }

    apps.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
            .then_with(|| a.exe.cmp(&b.exe))
    });
    apps
}

/// Records where an executable lives; returns its lowercase file name.
pub fn remember_exe_path(path: &Path) -> Option<String> {
    let exe = path.file_name()?.to_str()?.to_ascii_lowercase();
    KNOWN_PATHS.lock().insert(exe.clone(), path.to_path_buf());
    Some(exe)
}

/// Full path (or `.desktop` file path) of an executable for icon lookup.
pub fn known_exe_path(exe: &str) -> Option<PathBuf> {
    let lower = exe.to_ascii_lowercase();
    if let Some(path) = KNOWN_PATHS.lock().get(&lower).cloned() {
        return Some(path);
    }
    desktop_index()
        .lookup(&lower)
        .map(|info| info.desktop_path.clone())
}

/// Resolves the app's 32×32 desktop icon as `(width, height, top-down BGRA pixels)`.
pub fn exe_icon(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    // Direct image/SVG path (also useful for tests and custom desktop icon paths).
    if matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("svg" | "png")
    ) {
        return load_icon_bgra(path);
    }
    // `.desktop` file directly.
    if path.extension().and_then(|e| e.to_str()) == Some("desktop") {
        let contents = fs::read_to_string(path).ok()?;
        let info = parse_desktop_entry(&contents, path)?;
        let icon_file = find_icon_file(info.icon.as_deref()?)?;
        return load_icon_bgra(&icon_file);
    }
    // Executable path → look up matching `.desktop` entry's `Icon=`.
    let exe = path.file_name()?.to_str()?.to_ascii_lowercase();
    let info = desktop_index().lookup(&exe)?;
    let icon_file = find_icon_file(info.icon.as_deref()?)?;
    load_icon_bgra(&icon_file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    struct FakeProc(PathBuf);

    impl FakeProc {
        fn new() -> Self {
            static N: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "dsmaster-fakeproc-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn add(&self, pid: u32, cmdline: Option<&[u8]>, exe: Option<&str>, comm: Option<&str>) {
            let d = self.0.join(pid.to_string());
            fs::create_dir_all(&d).unwrap();
            if let Some(c) = cmdline {
                fs::write(d.join("cmdline"), c).unwrap();
            }
            if let Some(e) = exe {
                std::os::unix::fs::symlink(e, d.join("exe")).unwrap();
            }
            if let Some(c) = comm {
                fs::write(d.join("comm"), c).unwrap();
            }
        }
    }

    impl Drop for FakeProc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn wine_process_reports_windows_exe_name() {
        let p = FakeProc::new();
        p.add(
            100,
            Some(b"Z:\\home\\me\\Games\\ELDEN RING\\Game\\EldenRing.exe\0-flag\0"),
            Some("/home/me/.steam/proton/files/bin/wine64-preloader"),
            Some("EldenRing.exe\n"),
        );
        p.add(
            101,
            Some(b"C:/Program Files/Game/Launcher.EXE\0"),
            Some("/usr/bin/wine-preloader"),
            Some("Launcher.EXE\n"),
        );
        // Unix-style path to an .exe (some launchers keep it).
        p.add(
            102,
            Some(b"/home/me/games/foo/Bar.exe\0"),
            Some("/usr/bin/wine64-preloader"),
            None,
        );
        assert_eq!(process_name(&p.0, 100).as_deref(), Some("eldenring.exe"));
        assert_eq!(process_name(&p.0, 101).as_deref(), Some("launcher.exe"));
        assert_eq!(process_name(&p.0, 102).as_deref(), Some("bar.exe"));
    }

    #[test]
    fn native_process_uses_exe_link_then_comm() {
        let p = FakeProc::new();
        p.add(
            200,
            Some(b"/usr/bin/firefox\0-P\0"),
            Some("/usr/lib64/firefox/firefox"),
            Some("firefox\n"),
        );
        p.add(
            201,
            Some(b"python3\0script.py\0"),
            Some("/usr/bin/python3.13 (deleted)"),
            Some("python3\n"),
        );
        // exe link unreadable (other user's process): fall back to comm.
        p.add(202, Some(b"/opt/Foo/Foo\0"), None, Some("Foo\n"));
        // Kernel thread / zombie: empty cmdline, only comm.
        p.add(203, Some(b""), None, Some("kworker\n"));
        assert_eq!(process_name(&p.0, 200).as_deref(), Some("firefox"));
        assert_eq!(process_name(&p.0, 201).as_deref(), Some("python3.13"));
        assert_eq!(process_name(&p.0, 202).as_deref(), Some("foo"));
        assert_eq!(process_name(&p.0, 203).as_deref(), Some("kworker"));
        assert_eq!(process_name(&p.0, 999), None);
    }

    #[test]
    fn windows_path_detection() {
        assert!(looks_like_windows_exe(
            "C:\\windows\\system32\\explorer.exe"
        ));
        assert!(looks_like_windows_exe("z:/x"));
        assert!(looks_like_windows_exe("game.EXE"));
        assert!(looks_like_windows_exe("relative\\thing"));
        assert!(!looks_like_windows_exe("/usr/bin/steam"));
        assert!(!looks_like_windows_exe("bash"));
        assert_eq!(windows_basename("C:\\a/b\\c.exe"), Some("c.exe"));
        assert_eq!(windows_basename("C:\\dir\\"), None);
    }

    #[test]
    fn wm_class_fallback_only_trusts_exe_names() {
        assert_eq!(
            name_from_wm_class(b"eldenring.exe\0eldenring.exe\0").as_deref(),
            Some("eldenring.exe")
        );
        assert_eq!(
            name_from_wm_class(b"steam_app_123\0Game.EXE\0").as_deref(),
            Some("game.exe")
        );
        assert_eq!(name_from_wm_class(b"navigator\0firefox\0"), None);
        assert_eq!(name_from_wm_class(b""), None);
    }

    #[test]
    fn resolves_own_process_from_real_proc() {
        let name = process_name(Path::new("/proc"), std::process::id()).expect("own process");
        assert!(!name.is_empty());
        assert_eq!(name, name.to_lowercase());
    }

    /// Queries the live X server (read-only). Run with `cargo test -- --ignored x11`.
    #[test]
    #[ignore = "needs an X11/XWayland display"]
    fn live_x11_active_window_query() {
        let session = X11Session::connect().expect("connect to $DISPLAY");
        let name = session.active_app().expect("query succeeds");
        eprintln!("active X11 app: {name:?}");
    }

    /// End-to-end through the event loop on the live X server without touching desktop state:
    /// the "root" is an unmapped window we own, carrying `_NET_WM_PID` = our PID.
    #[test]
    #[ignore = "needs an X11/XWayland display"]
    fn live_x11_event_loop_emits_and_stops() {
        use x11rb::protocol::xproto::{CreateWindowAux, PropMode, WindowClass};
        use x11rb::wrapper::ConnectionExt as _;

        let (ctl, screen) = x11rb::connect(None).expect("connect to $DISPLAY");
        let root = ctl.setup().roots[screen].root;
        let win = ctl.generate_id().unwrap();
        ctl.create_window(
            0,
            win,
            root,
            -10,
            -10,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            0,
            &CreateWindowAux::new(),
        )
        .unwrap()
        .check()
        .unwrap();
        let atom = |n: &[u8]| ctl.intern_atom(false, n).unwrap().reply().unwrap().atom;
        let (net_active, net_pid) = (atom(b"_NET_ACTIVE_WINDOW"), atom(b"_NET_WM_PID"));
        ctl.change_property32(
            PropMode::REPLACE,
            win,
            net_pid,
            AtomEnum::CARDINAL,
            &[std::process::id()],
        )
        .unwrap();
        ctl.flush().unwrap();

        let (conn, _) = x11rb::connect(None).unwrap();
        let session = X11Session::watching(conn, win).expect("session");
        let (stop, worker_stop) = UnixStream::pair().unwrap();
        let (tx, rx) = bounded(4);
        let handle = thread::spawn(move || {
            matches!(session.run(&tx, &worker_stop, &mut None), RunEnd::Stopped)
        });

        thread::sleep(Duration::from_millis(100));
        assert!(rx.try_recv().is_err(), "nothing active yet");
        ctl.change_property32(PropMode::REPLACE, win, net_active, AtomEnum::WINDOW, &[win])
            .unwrap();
        ctl.flush().unwrap();
        let got = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("emitted on change");
        let expected = process_name(Path::new("/proc"), std::process::id()).unwrap();
        assert_eq!(got, expected);

        // Same window again: deduplicated. Focus leaving X11 and returning: re-emitted.
        let set_active = |w: u32| {
            ctl.change_property32(PropMode::REPLACE, win, net_active, AtomEnum::WINDOW, &[w])
                .unwrap();
            ctl.flush().unwrap();
        };
        set_active(win);
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
        set_active(0);
        // Notifications carry no value; the state is read when they are processed.
        thread::sleep(Duration::from_millis(100));
        set_active(win);
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).as_deref(),
            Ok(expected.as_str())
        );

        let t = Instant::now();
        drop(stop);
        assert!(handle.join().unwrap(), "run ended by stop");
        assert!(t.elapsed() < Duration::from_millis(500));
        let _ = ctl.destroy_window(win);
        let _ = ctl.flush();
    }

    #[test]
    fn wait_for_stop_times_out_or_wakes_on_stop() {
        let (stop, worker_stop) = UnixStream::pair().unwrap();
        worker_stop
            .set_read_timeout(Some(Duration::from_millis(1)))
            .unwrap();
        assert!(!wait_for_stop(&worker_stop));
        worker_stop
            .set_read_timeout(Some(RECONNECT_INTERVAL))
            .unwrap();
        let t = Instant::now();
        let waiter = thread::spawn(move || wait_for_stop(&worker_stop));
        thread::sleep(Duration::from_millis(20));
        drop(stop);
        assert!(waiter.join().unwrap());
        assert!(t.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn receiver_stays_connected_and_drop_is_prompt() {
        let w = ForegroundAppWatcher::start();
        // Give the thread a moment to connect (or fail) and block.
        thread::sleep(Duration::from_millis(100));
        assert!(matches!(
            w.receiver().try_recv(),
            Ok(_) | Err(crossbeam_channel::TryRecvError::Empty)
        ));
        let t = Instant::now();
        drop(w);
        assert!(
            t.elapsed() < Duration::from_secs(1),
            "drop took {:?}",
            t.elapsed()
        );
    }

    #[test]
    fn normalizes_wayland_app_ids() {
        assert_eq!(
            normalize_wayland_app_id("org.example.MyGame.desktop").as_deref(),
            Some("mygame")
        );
        assert_eq!(
            normalize_wayland_app_id("com.valvesoftware.Steam").as_deref(),
            Some("steam")
        );
        assert_eq!(
            normalize_wayland_app_id("EldenRing.exe").as_deref(),
            Some("eldenring.exe")
        );
        assert_eq!(
            normalize_wayland_app_id("steam_app_1245620").as_deref(),
            Some("steam_app_1245620")
        );
        assert_eq!(normalize_wayland_app_id("   "), None);
    }

    #[test]
    fn parses_desktop_entries_and_exec_lines() {
        let entry = "\
[Desktop Entry]
Type=Application
Name=Super Game
Exec=env SDL_VIDEODRIVER=wayland /usr/bin/supergame %U
Icon=supergame
[Desktop Action Foo]
Name=Ignored Action
";
        let info = parse_desktop_entry(entry, Path::new("/tmp/supergame.desktop")).unwrap();
        assert_eq!(info.name, "Super Game");
        assert_eq!(info.icon.as_deref(), Some("supergame"));
        assert_eq!(info.exec_exe.as_deref(), Some("supergame"));

        assert_eq!(
            exec_basename_from_desktop("flatpak run --branch=stable com.heroicgameslauncher.hgl @@ %u")
                .as_deref(),
            Some("hgl")
        );

        let hidden = "[Desktop Entry]\nType=Application\nName=Hidden\nNoDisplay=true\n";
        assert!(parse_desktop_entry(hidden, Path::new("/tmp/h.desktop")).is_none());
    }

    #[test]
    fn remembers_paths_and_renders_svg_icon_as_bgra() {
        let p = FakeProc::new();
        let svg_path = p.0.join("red.svg");
        fs::write(
            &svg_path,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" fill="#ff0000"/></svg>"##,
        )
        .unwrap();
        assert_eq!(
            remember_exe_path(Path::new("/opt/TestApp/MyApp")).as_deref(),
            Some("myapp")
        );
        assert_eq!(
            known_exe_path("MyApp").as_deref(),
            Some(Path::new("/opt/TestApp/MyApp"))
        );
        let (w, h, bgra) = exe_icon(&svg_path).expect("svg icon");
        assert_eq!((w, h), (32, 32));
        assert_eq!(bgra.len(), 32 * 32 * 4);
        // Pure red (#ff0000) in BGRA is [B=0, G=0, R=255, A=255].
        assert_eq!(&bgra[..4], &[0, 0, 255, 255]);
    }
}
