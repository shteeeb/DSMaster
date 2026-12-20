//! Centralized Spectrum motion tokens, easing helpers, and `Reduced Motion` state.
//!
//! All Spectrum micro-interactions and surface transitions route through [`MotionPrefs`] so
//! enabling **Reduce motion** cleanly disables non-essential motion across the entire app,
//! and every non-capture animation is oneshot (zero idle CPU once settled).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, Global, IntoElement, Styled,
    ease_out_quint, pulsating_between, px,
};

/// Fast micro-interaction duration (switch thumb, handle grip, active indicator).
pub const FAST_MS: u64 = 135;
/// Standard Spectrum control & reveal duration (segmented pill, tab underline, toast, inspector).
pub const BASE_MS: u64 = 180;
/// Emphasized content transition duration (sub-tab switch, card stagger window).
pub const EMPHASIS_MS: u64 = 220;
/// Delay step between staggered cards entering a page.
pub const STAGGER_STEP_MS: f32 = 35.0;
/// Maximum stagger index so deep lists never lag noticeably.
pub const MAX_STAGGER_SLOTS: usize = 3;

/// Global flag reflecting `AppConfig::reduce_motion`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MotionPrefs {
    pub reduce_motion: bool,
}

impl Global for MotionPrefs {}

impl MotionPrefs {
    #[inline]
    pub fn reduced(cx: &App) -> bool {
        cx.try_global::<Self>().is_some_and(|m| m.reduce_motion)
    }

    #[inline]
    pub fn set_reduced(cx: &mut App, reduce_motion: bool) {
        if cx.try_global::<Self>().map(|m| m.reduce_motion) != Some(reduce_motion) {
            cx.set_global(Self { reduce_motion });
        }
    }
}

/// Linear interpolation clamped to `t ∈ [0.0, 1.0]`.
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    a + (b - a) * t
}

/// Per-channel sRGB linear blend between two `0xRRGGBB` colors for smooth track/surface transitions.
#[inline]
pub fn lerp_color(c0: u32, c1: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let r0 = ((c0 >> 16) & 0xFF) as f32;
    let g0 = ((c0 >> 8) & 0xFF) as f32;
    let b0 = (c0 & 0xFF) as f32;
    let r1 = ((c1 >> 16) & 0xFF) as f32;
    let g1 = ((c1 >> 8) & 0xFF) as f32;
    let b1 = (c1 & 0xFF) as f32;
    let r = (r0 + (r1 - r0) * t).round().clamp(0.0, 255.0) as u32;
    let g = (g0 + (g1 - g0) * t).round().clamp(0.0, 255.0) as u32;
    let b = (b0 + (b1 - b0) * t).round().clamp(0.0, 255.0) as u32;
    (r << 16) | (g << 8) | b
}

/// Maps normalized animation time `t ∈ [0.0, 1.0]` over `total_ms` into a delayed, eased
/// per-card progress for staggered entrances.
#[inline]
pub fn staggered_progress(t: f32, slot_index: usize, total_ms: f32) -> f32 {
    let total_ms = total_ms.max(1.0);
    let delay_ms = (slot_index.min(MAX_STAGGER_SLOTS) as f32) * STAGGER_STEP_MS;
    let elapsed_ms = t.clamp(0.0, 1.0) * total_ms;
    let active_ms = (total_ms - delay_ms).max(1.0);
    let local = ((elapsed_ms - delay_ms) / active_ms).clamp(0.0, 1.0);
    1.0 - (1.0 - local).powi(5)
}

/// Smooth fade + vertical slide entrance (`dy_px` → `0`). Short-circuits when `reduced` is true.
pub fn enter_slide<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    duration_ms: u64,
    dy_px: f32,
    reduced: bool,
) -> AnyElement {
    if reduced {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
        move |el, t| el.opacity(t).relative().top(px(dy_px * (1.0 - t))),
    )
    .into_any_element()
}

/// Staggered card fade + gentle rise for page entrances (`35ms` step, capped at 3 slots).
pub fn enter_staggered<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    slot_index: usize,
    reduced: bool,
) -> AnyElement {
    if reduced {
        return el.into_any_element();
    }
    let total_ms = (EMPHASIS_MS as f32) + (slot_index.min(MAX_STAGGER_SLOTS) as f32) * STAGGER_STEP_MS;
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(total_ms.round() as u64)),
        move |el, t| {
            let p = staggered_progress(t, slot_index, total_ms);
            el.opacity(p).relative().top(px(8.0 * (1.0 - p)))
        },
    )
    .into_any_element()
}

/// Subtle breathing opacity pulse active ONLY while `active && !reduced` (e.g. hotkey/turbo capture).
/// Stops completely the moment `active` becomes `false` so idle CPU stays zero.
pub fn pulse_while<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    active: bool,
    reduced: bool,
) -> AnyElement {
    if !active || reduced {
        return el.into_any_element();
    }
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(1200))
            .repeat()
            .with_easing(pulsating_between(0.68, 1.0)),
        |el, alpha| el.opacity(alpha),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_and_color_blend_endpoints_and_midpoint() {
        assert!((lerp(2.0, 16.0, 0.0) - 2.0).abs() < 1e-5);
        assert!((lerp(2.0, 16.0, 0.5) - 9.0).abs() < 1e-5);
        assert!((lerp(2.0, 16.0, 1.0) - 16.0).abs() < 1e-5);
        assert!((lerp(2.0, 16.0, 2.0) - 16.0).abs() < 1e-5);

        assert_eq!(lerp_color(0x000000, 0xFFFFFF, 0.0), 0x000000);
        assert_eq!(lerp_color(0x000000, 0xFFFFFF, 1.0), 0xFFFFFF);
        assert_eq!(lerp_color(0x000000, 0xFEFEFE, 0.5), 0x7F7F7F);
    }

    #[test]
    fn staggered_progress_delays_later_slots_and_reaches_one() {
        let total = 290.0;
        assert_eq!(staggered_progress(0.0, 0, total), 0.0);
        assert_eq!(staggered_progress(0.0, 2, total), 0.0);
        // At 20% elapsed (58ms), slot 0 has started while slot 2 (70ms delay) is still at 0.
        assert!(staggered_progress(0.2, 0, total) > 0.0);
        assert_eq!(staggered_progress(0.2, 2, total), 0.0);
        // All slots settle cleanly to 1.0 at t=1.0.
        for slot in 0..=4 {
            assert!((staggered_progress(1.0, slot, total) - 1.0).abs() < 1e-5);
        }
    }
}
