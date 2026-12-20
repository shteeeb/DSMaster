use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, FontWeight, IntoElement, RenderOnce,
    SharedString, Window, div, ease_out_quint, prelude::*, px,
};

use super::motion::{EMPHASIS_MS, MotionPrefs, lerp, lerp_color};
use crate::ui::theme::{Theme, color, color_alpha, metrics};

struct StatusDotState {
    last_tone: StatusTone,
    from_tone: StatusTone,
    anim_gen: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusTone {
    #[default]
    Neutral,
    Informative,
    Positive,
    Notice,
    Negative,
}

impl StatusTone {
    pub fn dot_color(self, theme: &Theme) -> u32 {
        match self {
            Self::Neutral => theme.neutral_dot,
            Self::Informative => theme.informative,
            Self::Positive => theme.positive,
            Self::Notice => theme.notice,
            Self::Negative => theme.negative,
        }
    }
}

/// Spectrum Status Light (`sp-status-light`): crisp 8px semantic dot + label.
/// Call `.animated(id)` for a smooth tone blend + one-shot connect halo ripple.
#[derive(IntoElement)]
pub struct SpStatusLight {
    label: SharedString,
    tone: StatusTone,
    anim_id: Option<ElementId>,
}

impl SpStatusLight {
    pub fn new(label: impl Into<SharedString>, tone: StatusTone) -> Self {
        Self {
            label: label.into(),
            tone,
            anim_id: None,
        }
    }

    pub fn animated(mut self, id: impl Into<ElementId>) -> Self {
        self.anim_id = Some(id.into());
        self
    }
}

impl RenderOnce for SpStatusLight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let dot_hex = self.tone.dot_color(&theme);

        let dot_el: AnyElement = if let Some(anim_id) = self.anim_id {
            let state_key = ElementId::NamedChild(Box::new(anim_id.clone()), "sp-sl-st".into());
            let state = window.use_keyed_state(state_key, cx, |_, _| StatusDotState {
                last_tone: self.tone,
                from_tone: self.tone,
                anim_gen: 0,
            });
            let (from_tone, anim_gen) = state.update(cx, |s, _| {
                if s.last_tone != self.tone {
                    s.from_tone = s.last_tone;
                    s.last_tone = self.tone;
                    s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
                }
                (s.from_tone, s.anim_gen)
            });

            if !reduced && anim_gen > 0 {
                let from_hex = from_tone.dot_color(&theme);
                let dot_anim_id = ElementId::NamedChild(
                    Box::new(anim_id.clone()),
                    format!("sp-sl-dot-{anim_gen}").into(),
                );
                let mut holder = div()
                    .relative()
                    .size(px(8.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(div().size(px(8.0)).rounded_full().with_animation(
                        dot_anim_id,
                        Animation::new(Duration::from_millis(EMPHASIS_MS))
                            .with_easing(ease_out_quint()),
                        move |el, t| el.bg(color(lerp_color(from_hex, dot_hex, t))),
                    ));

                // One-shot expanding halo ripple when transitioning from Offline → Connected/Active.
                if from_tone == StatusTone::Neutral && self.tone != StatusTone::Neutral {
                    let ring_anim_id = ElementId::NamedChild(
                        Box::new(anim_id),
                        format!("sp-sl-ring-{anim_gen}").into(),
                    );
                    holder = holder.child(
                        div()
                            .absolute()
                            .rounded_full()
                            .border_1()
                            .with_animation(
                                ring_anim_id,
                                Animation::new(Duration::from_millis(420))
                                    .with_easing(ease_out_quint()),
                                move |el, t| {
                                    let sz = lerp(8.0, 22.0, t);
                                    let off = (8.0 - sz) * 0.5;
                                    let alpha =
                                        ((1.0 - t) * 0.65 * 255.0).round().clamp(0.0, 255.0) as u8;
                                    el.left(px(off))
                                        .top(px(off))
                                        .size(px(sz))
                                        .border_color(color_alpha(dot_hex, alpha))
                                },
                            ),
                    );
                }
                holder.into_any_element()
            } else {
                div()
                    .size(px(8.0))
                    .rounded_full()
                    .bg(color(dot_hex))
                    .flex_shrink_0()
                    .into_any_element()
            }
        } else {
            div()
                .size(px(8.0))
                .rounded_full()
                .bg(color(dot_hex))
                .flex_shrink_0()
                .into_any_element()
        };

        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .flex_shrink_0()
            .child(dot_el)
            .child(
                div()
                    .text_size(px(13.0))
                    .text_color(color(theme.gray_800))
                    .whitespace_nowrap()
                    .child(self.label),
            )
    }
}

/// Spectrum Inline Alert (`sp-inline-alert`): flat bordered callout banner with semantic border,
/// title, optional body description, and optional trailing action slot.
#[derive(IntoElement)]
pub struct SpInlineAlert {
    title: SharedString,
    body: Option<SharedString>,
    tone: StatusTone,
    action: Option<AnyElement>,
}

impl SpInlineAlert {
    pub fn new(title: impl Into<SharedString>, tone: StatusTone) -> Self {
        Self {
            title: title.into(),
            body: None,
            tone,
            action: None,
        }
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for SpInlineAlert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let border_col = match self.tone {
            StatusTone::Neutral => theme.border_field,
            StatusTone::Informative => theme.informative,
            StatusTone::Positive => theme.positive,
            StatusTone::Notice => theme.notice,
            StatusTone::Negative => theme.negative,
        };
        let dot_col = self.tone.dot_color(&theme);

        let mut text_col = div().flex().flex_col().flex_1().gap(px(2.0)).min_w(px(0.0)).child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.gray_900))
                .child(self.title),
        );
        if let Some(body) = self.body {
            text_col = text_col.child(
                div()
                    .text_size(px(13.0))
                    .text_color(color(theme.text_secondary))
                    .child(body),
            );
        }

        let mut root = div()
            .w_full()
            .flex_shrink_0()
            .px(px(16.0))
            .py(px(12.0))
            .rounded(metrics::RADIUS_MD)
            .bg(color(theme.bg_panel))
            .border_1()
            .border_color(color(border_col))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .min_w(px(0.0))
                    .flex_1()
                    .child(
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .bg(color(dot_col))
                            .flex_shrink_0(),
                    )
                    .child(text_col),
            );

        if let Some(action) = self.action {
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .child(action),
            );
        }
        root
    }
}
