//! Page renderers extracted out of `src/ui/mod.rs`, built on `src/ui/spectrum/`.

mod audio;
mod device_info;
mod lighting;
mod motion_remap;
mod overview;
mod settings;
mod sticks;
mod triggers;

use std::rc::Rc;

use gpui::{AnyElement, App, Context, Div, FontWeight, SharedString, div, prelude::*, px};

use super::spectrum::motion::enter_staggered;
use super::spectrum::{MotionPrefs, SpSegmentedControl, SpSlider};
use super::theme::{Theme, color};
use super::widgets::text_tooltip;
use super::{ActiveSlider, DsMasterView};

/// Standard Spectrum page title + quiet subtitle header block.
pub(super) fn page_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.gray_900))
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(color(theme.text_muted))
                .child(subtitle.into()),
        )
}

impl DsMasterView {
    /// Builds a Spectrum hollow-handle [`SpSlider`] wired to both DSMaster's window-level drag
    /// tracking and keyboard Arrow/Shift/Home/End stepping.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_sp_slider(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value_text: impl Into<SharedString>,
        ratio: f32,
        step: f32,
        accent: bool,
        disabled: bool,
        slider: ActiveSlider,
        cx: &mut Context<Self>,
    ) -> SpSlider {
        let view_weak = cx.entity().downgrade();
        let dragging = self.active_slider.is_some_and(|(s, _, _)| s == slider);
        let label_str: SharedString = label.into();
        let mut s = SpSlider::new(id.into(), ratio)
            .value_text(value_text)
            .step(step)
            .dragging(dragging)
            .disabled(disabled)
            .bounds_slot(slider.slot(), Rc::clone(&self.slider_bounds))
            .on_mouse_down({
                let view = view_weak.clone();
                move |ev, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.start_slider_drag(slider, ev.position.x, cx);
                    });
                }
            })
            .on_keyboard_change({
                let view = view_weak.clone();
                move |next_ratio, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.apply_slider_live(slider, next_ratio, cx);
                        this.commit_config(cx);
                    });
                }
            });
        if slider.default_ratio().is_some() {
            s = s
                .tooltip(text_tooltip(crate::i18n::t("ctrl-slider-reset-tooltip")))
                .on_reset({
                let view = view_weak;
                move |_, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.reset_slider_to_default(slider, cx);
                    });
                }
            });
        }
        if !label_str.is_empty() {
            s = s.label(label_str);
        }
        if accent {
            s = s.accent();
        }
        s
    }

    /// Wraps a top-level page card in a staggered Spectrum entrance animation
    /// (first 3 slots stagger by 35 ms; subsequent cards enter with the 3rd slot;
    /// zero animation when Reduce motion is enabled).
    pub(crate) fn card_enter(&self, el: impl IntoElement, slot_index: usize, cx: &App) -> AnyElement {
        self.card_enter_tab(el, 0, slot_index, cx)
    }

    /// Variant of [`Self::card_enter`] keyed by a page sub-tab index so switching
    /// tabs inside a page replays the staggered card entrance cleanly without
    /// stacking nested opacity/slide wrappers.
    pub(crate) fn card_enter_tab(
        &self,
        el: impl IntoElement,
        tab_index: usize,
        slot_index: usize,
        cx: &App,
    ) -> AnyElement {
        let key = self
            .page_enter_gen
            .wrapping_mul(64)
            .wrapping_add((tab_index & 0x7).wrapping_mul(8))
            .wrapping_add(slot_index & 0x7);
        enter_staggered(
            div().w_full().flex_shrink_0().child(el),
            ("sp-card-enter", key),
            slot_index,
            MotionPrefs::reduced(cx),
        )
    }

    /// Spectrum Processed / Raw stick preview switcher shown on Sticks, Triggers, and Audio.
    pub(crate) fn render_raw_output_toggle(&self, cx: &mut Context<Self>) -> Div {
        let view_weak = cx.entity().downgrade();
        div().child(
            SpSegmentedControl::new(
                "raw-output-seg",
                vec![
                    crate::i18n::t("ctrl-output-processed"),
                    crate::i18n::t("ctrl-output-raw"),
                ],
            )
                .selected(usize::from(self.show_raw_sticks))
                .on_select(move |idx, _, cx| {
                    let show_raw = idx == 1;
                    let _ = view_weak.update(cx, |this, cx| {
                        this.show_raw_sticks = show_raw;
                        cx.notify();
                    });
                }),
        )
    }
}
