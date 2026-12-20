use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyView, App, Bounds, ElementId, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, RenderOnce, SharedString, Window, canvas,
    div, ease_out_quint, prelude::*, px, relative,
};

use super::focus::{FocusGate, apply_focus_ring, resolve_focus_handle, step_ratio};
use super::motion::{MotionPrefs, lerp};
use crate::ui::theme::{FONT_MONO, Theme, color};
use crate::ui::widgets::SLIDER_SLOTS;

type RatioHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
type ResetHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;
type SliderBoundsStore = Rc<RefCell<[Bounds<Pixels>; SLIDER_SLOTS]>>;

struct SliderAnimState {
    last_dragging: bool,
    grip_gen: u64,
    last_ratio: f32,
    from_ratio: f32,
    ratio_gen: u64,
    glide_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SliderTone {
    #[default]
    Neutral,
    Accent,
    Positive,
}

/// Spectrum hollow-handle slider (`sp-slider`): 2px hairline track, 16px hollow circular
/// handle that expands to a 5px border while dragging, hybrid window-drag bounds capture,
/// and full keyboard stepping (`ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown`/`Shift`/`Home`/`End`).
#[derive(IntoElement)]
pub struct SpSlider {
    id: ElementId,
    label: Option<SharedString>,
    value_text: Option<SharedString>,
    fill_ratio: f32,
    step: f32,
    dragging: bool,
    disabled: bool,
    tone: SliderTone,
    bounds_slot: Option<(usize, SliderBoundsStore)>,
    focus_handle: Option<FocusHandle>,
    tooltip: Option<TooltipBuilder>,
    on_mouse_down: Option<MouseDownHandler>,
    on_keyboard_change: Option<RatioHandler>,
    on_reset: Option<ResetHandler>,
}

impl SpSlider {
    pub fn new(id: impl Into<ElementId>, fill_ratio: f32) -> Self {
        Self {
            id: id.into(),
            label: None,
            value_text: None,
            fill_ratio: fill_ratio.clamp(0.0, 1.0),
            step: 0.01,
            dragging: false,
            disabled: false,
            tone: SliderTone::Neutral,
            bounds_slot: None,
            focus_handle: None,
            tooltip: None,
            on_mouse_down: None,
            on_keyboard_change: None,
            on_reset: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step.clamp(0.001, 0.5);
        self
    }

    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accent(mut self) -> Self {
        self.tone = SliderTone::Accent;
        self
    }

    pub fn positive(mut self) -> Self {
        self.tone = SliderTone::Positive;
        self
    }

    /// Connects this slider to DSMaster's existing window-level slider bounds array.
    pub fn bounds_slot(
        mut self,
        slot: usize,
        store: Rc<RefCell<[Bounds<Pixels>; SLIDER_SLOTS]>>,
    ) -> Self {
        self.bounds_slot = Some((slot, store));
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    pub fn on_keyboard_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_keyboard_change = Some(Rc::new(handler));
        self
    }

    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }

    pub fn tooltip(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    ) -> Self {
        self.tooltip = Some(Box::new(builder));
        self
    }
}

impl RenderOnce for SpSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let ratio = self.fill_ratio.clamp(0.0, 1.0);
        let anim_key = ElementId::NamedChild(Box::new(self.id.clone()), "sp-sl-anim".into());
        let anim_state = window.use_keyed_state(anim_key, cx, |_, _| SliderAnimState {
            last_dragging: self.dragging,
            grip_gen: 0,
            last_ratio: ratio,
            from_ratio: ratio,
            ratio_gen: 0,
            glide_active: false,
        });
        let (grip_gen, from_ratio, ratio_gen, glide_active) = anim_state.update(cx, |s, _| {
            if s.last_dragging != self.dragging {
                s.last_dragging = self.dragging;
                s.grip_gen = s.grip_gen.wrapping_add(1).max(1);
            }
            if self.dragging {
                s.last_ratio = ratio;
                s.from_ratio = ratio;
                s.glide_active = false;
            } else if (ratio - s.last_ratio).abs() > 0.002 {
                s.from_ratio = s.last_ratio;
                s.last_ratio = ratio;
                s.ratio_gen = s.ratio_gen.wrapping_add(1).max(1);
                s.glide_active = true;
            }
            (s.grip_gen, s.from_ratio, s.ratio_gen, s.glide_active)
        });
        let use_ratio_glide = !reduced && !self.dragging && glide_active && ratio_gen > 0;
        let slider_id = self.id.clone();
        let (fill_col, handle_border_col, hover_border_col) = match self.tone {
            SliderTone::Accent => (
                theme.accent_default,
                theme.accent_default,
                theme.accent_hover,
            ),
            SliderTone::Positive => (theme.positive, theme.positive, theme.positive),
            SliderTone::Neutral => (theme.gray_700, theme.gray_800, theme.gray_900),
        };

        let mut track_area = div()
            .id(self.id)
            .relative()
            .w_full()
            .h(px(20.0))
            .rounded(px(4.0))
            .flex()
            .items_center();

        if let Some((slot, store)) = self.bounds_slot {
            track_area = track_area.child(
                div().absolute().inset_0().child(
                    canvas(
                        move |bounds, _, _| {
                            store.borrow_mut()[slot] = bounds;
                        },
                        |_, _, _, _| {},
                    )
                    .size_full(),
                ),
            );
        }

        // 2px Spectrum hairline track
        let fill_bar = if use_ratio_glide {
            let fill_anim_id = ElementId::NamedChild(
                Box::new(slider_id.clone()),
                format!("sp-sl-fill-{ratio_gen}").into(),
            );
            div()
                .h_full()
                .bg(color(fill_col))
                .with_animation(
                    fill_anim_id,
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    move |el, t| el.w(relative(lerp(from_ratio, ratio, t))),
                )
                .into_any_element()
        } else {
            div()
                .h_full()
                .w(relative(ratio))
                .bg(color(fill_col))
                .into_any_element()
        };
        track_area = track_area.child(
            div()
                .w_full()
                .h(px(2.0))
                .rounded(px(1.0))
                .bg(color(theme.gray_400))
                .overflow_hidden()
                .child(fill_bar),
        );

        // 16px hollow circular thumb (border thickens from 2px to 5px while dragging)
        let mut thumb = div()
            .ml(px(-8.0))
            .size(px(16.0))
            .rounded_full()
            .bg(color(theme.bg_panel))
            .border_color(color(handle_border_col))
            .when(!self.disabled && !self.dragging, |d| {
                d.hover(move |s| s.border_color(color(hover_border_col)))
            });

        thumb = apply_focus_ring(thumb, &focus, self.disabled, theme, px(2.0));

        let thumb_el = if grip_gen > 0 && !reduced {
            let dragging = self.dragging;
            let anim_id = ElementId::NamedChild(
                Box::new(slider_id.clone()),
                format!("sp-sl-grip-{grip_gen}").into(),
            );
            thumb
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(110)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if dragging { t } else { 1.0 - t };
                        el.border(px(lerp(2.0, 5.0, p)))
                    },
                )
                .into_any_element()
        } else {
            let thumb = if self.dragging {
                thumb.border(px(5.0))
            } else {
                thumb.border_2()
            };
            thumb.into_any_element()
        };

        let thumb_pos = if use_ratio_glide {
            let pos_anim_id = ElementId::NamedChild(
                Box::new(slider_id),
                format!("sp-sl-pos-{ratio_gen}").into(),
            );
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(thumb_el)
                .with_animation(
                    pos_anim_id,
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    move |el, t| el.left(relative(lerp(from_ratio, ratio, t))),
                )
                .into_any_element()
        } else {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(ratio))
                .flex()
                .items_center()
                .child(thumb_el)
                .into_any_element()
        };

        track_area = track_area.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(8.0))
                .right(px(8.0))
                .flex()
                .items_center()
                .child(thumb_pos),
        );

        if let Some(tip) = self.tooltip {
            track_area = track_area.tooltip(tip);
        }

        if self.disabled {
            track_area = track_area.opacity(0.56).cursor_default();
        } else {
            track_area = track_area.cursor_pointer();
            let focus_md = focus.clone();
            let on_md = self.on_mouse_down;
            let on_reset = self.on_reset;
            if on_md.is_some() || on_reset.is_some() {
                track_area =
                    track_area.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        window.focus(&focus_md);
                        if ev.click_count == 2
                            && let Some(reset) = &on_reset
                        {
                            reset(window, cx);
                        } else if let Some(md) = &on_md {
                            md(ev, window, cx);
                        }
                    });
            }
            if let Some(on_kb) = self.on_keyboard_change {
                let step = self.step;
                track_area = track_area.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if FocusGate::is_capturing(cx) {
                        return;
                    }
                    let m = &ev.keystroke.modifiers;
                    if m.control || m.alt || m.platform || m.function {
                        return;
                    }
                    if let Some(next) = step_ratio(ratio, step, ev.keystroke.key.as_str(), m.shift)
                    {
                        cx.stop_propagation();
                        if (next - ratio).abs() > 1e-5 {
                            on_kb(next, window, cx);
                        }
                    }
                });
            }
        }

        if self.label.is_none() && self.value_text.is_none() {
            return div().flex_1().min_w(px(0.0)).child(track_area);
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .when_some(self.label, |d, lbl| {
                        d.child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color(theme.text_secondary))
                                .child(lbl),
                        )
                    })
                    .when_some(self.value_text, |d, val| {
                        let val_col = if self.dragging {
                            match self.tone {
                                SliderTone::Accent => theme.accent_default,
                                SliderTone::Positive => theme.positive,
                                SliderTone::Neutral => theme.gray_900,
                            }
                        } else {
                            theme.text_primary
                        };
                        d.child(
                            div()
                                .text_size(px(12.5))
                                .font_family(FONT_MONO)
                                .font_weight(if self.dragging {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(color(val_col))
                                .child(val),
                        )
                    }),
            )
            .child(track_area)
    }
}
