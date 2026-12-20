use gpui::{
    App, ElementId, FocusHandle, Global, InteractiveElement, KeyDownEvent, Pixels, Styled, Window,
    px,
};

use crate::ui::theme::{Theme, color};

/// Global guard indicating whether DSMaster is currently capturing raw keystrokes
/// (e.g., remap hotkey or turbo capture). When active, Spectrum controls skip
/// keyboard activation so capture receives every key cleanly.
#[derive(Debug, Default, Clone, Copy)]
pub struct FocusGate {
    pub capture_active: bool,
}

impl Global for FocusGate {}

impl FocusGate {
    #[inline]
    pub fn is_capturing(cx: &App) -> bool {
        cx.try_global::<Self>().is_some_and(|g| g.capture_active)
    }

    #[inline]
    pub fn set_capturing(cx: &mut App, capturing: bool) {
        if cx.try_global::<Self>().map(|g| g.capture_active) != Some(capturing) {
            cx.set_global(Self {
                capture_active: capturing,
            });
        }
    }
}

/// Acquires a stable per-control [`FocusHandle`] keyed by `id`, or returns `explicit` if provided.
pub fn resolve_focus_handle(
    id: &ElementId,
    explicit: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    if let Some(handle) = explicit {
        return handle;
    }
    let key = ElementId::NamedChild(Box::new(id.clone()), "sp-focus".into());
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// Attaches GPUI tab-stop tracking and Spectrum's crisp 2px focus ring (`theme.focus_ring`).
pub fn apply_focus_ring<E: InteractiveElement + Styled>(
    el: E,
    handle: &FocusHandle,
    disabled: bool,
    theme: Theme,
    offset: Pixels,
) -> E {
    if disabled {
        el.tab_stop(false)
    } else {
        el.track_focus(handle)
            .tab_stop(true)
            .focus(move |s| s.shadow(theme.focus_ring_shadow(offset)))
    }
}

/// Focus ring variant for recessed/bordered inputs where a direct border highlight + subtle ring fits cleanly.
pub fn apply_field_focus_ring<E: InteractiveElement + Styled>(
    el: E,
    handle: &FocusHandle,
    disabled: bool,
    theme: Theme,
) -> E {
    if disabled {
        el.tab_stop(false)
    } else {
        el.track_focus(handle).tab_stop(true).focus(move |s| {
            s.border_color(color(theme.focus_ring))
                .shadow(theme.focus_ring_shadow(px(1.0)))
        })
    }
}

/// Returns true when the keystroke should activate a focused button, switch, or list row.
pub fn is_activate_key(ev: &KeyDownEvent) -> bool {
    let m = &ev.keystroke.modifiers;
    if m.control || m.alt || m.platform || m.function {
        return false;
    }
    matches!(ev.keystroke.key.as_str(), "enter" | "space")
}

/// Computes the next normalized `0.0..=1.0` ratio for slider keyboard stepping.
pub fn step_ratio(current: f32, step: f32, key: &str, shift: bool) -> Option<f32> {
    let delta = if shift {
        (step * 10.0).min(0.25)
    } else {
        step.max(0.001)
    };
    let next = match key {
        "left" | "down" => (current - delta).clamp(0.0, 1.0),
        "right" | "up" => (current + delta).clamp(0.0, 1.0),
        "home" => 0.0,
        "end" => 1.0,
        _ => return None,
    };
    Some(next)
}

/// Computes the next selected index for segmented controls, pickers, and swatch groups.
pub fn step_index(current: usize, len: usize, key: &str, wrap: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let cur = current.min(len - 1);
    let next = match key {
        "left" | "up" => {
            if cur == 0 {
                if wrap { len - 1 } else { 0 }
            } else {
                cur - 1
            }
        }
        "right" | "down" => {
            if cur + 1 >= len {
                if wrap { 0 } else { len - 1 }
            } else {
                cur + 1
            }
        }
        "home" => 0,
        "end" => len - 1,
        _ => return None,
    };
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_keyboard_step_clamps_and_scales_with_shift() {
        assert_eq!(step_ratio(0.5, 0.01, "right", false), Some(0.51));
        assert_eq!(step_ratio(0.5, 0.01, "left", false), Some(0.49));
        assert_eq!(step_ratio(0.5, 0.01, "right", true), Some(0.6));
        assert_eq!(step_ratio(0.02, 0.05, "left", false), Some(0.0));
        assert_eq!(step_ratio(0.98, 0.05, "right", false), Some(1.0));
        assert_eq!(step_ratio(0.42, 0.01, "home", false), Some(0.0));
        assert_eq!(step_ratio(0.42, 0.01, "end", false), Some(1.0));
        assert_eq!(step_ratio(0.42, 0.01, "a", false), None);
    }

    #[test]
    fn index_stepping_handles_wrap_and_bounds() {
        assert_eq!(step_index(0, 3, "left", true), Some(2));
        assert_eq!(step_index(0, 3, "left", false), Some(0));
        assert_eq!(step_index(2, 3, "right", true), Some(0));
        assert_eq!(step_index(2, 3, "right", false), Some(2));
        assert_eq!(step_index(1, 3, "home", true), Some(0));
        assert_eq!(step_index(1, 3, "end", true), Some(2));
        assert_eq!(step_index(0, 0, "down", true), None);
    }
}
