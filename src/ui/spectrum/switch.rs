use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyView, App, ElementId, FocusHandle, IntoElement, KeyDownEvent,
    RenderOnce, SharedString, Window, div, ease_out_quint, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle};
use super::motion::{FAST_MS, MotionPrefs, lerp, lerp_color};
use crate::ui::theme::{Theme, color};

type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;

struct SwitchAnimState {
    last_checked: bool,
    anim_gen: u64,
}

/// Spectrum toggle switch (`sp-switch`, 30×16px pill, 2px border, 10px handle).
/// Supports neutral `Standard` and Glacial Teal `Emphasized` variants plus Space/Enter toggling.
#[derive(IntoElement)]
pub struct SpSwitch {
    id: ElementId,
    checked: bool,
    emphasized: bool,
    disabled: bool,
    label: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    tooltip: Option<TooltipBuilder>,
    on_change: Option<ToggleHandler>,
}

impl SpSwitch {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            emphasized: false,
            disabled: false,
            label: None,
            focus_handle: None,
            tooltip: None,
            on_change: None,
        }
    }

    pub fn emphasized(mut self, emphasized: bool) -> Self {
        self.emphasized = emphasized;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn tooltip(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    ) -> Self {
        self.tooltip = Some(Box::new(builder));
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let next_checked = !self.checked;

        let anim_key = ElementId::NamedChild(Box::new(self.id.clone()), "sp-sw-anim".into());
        let anim_state = window.use_keyed_state(anim_key, cx, |_, _| SwitchAnimState {
            last_checked: self.checked,
            anim_gen: 0,
        });
        let anim_gen = anim_state.update(cx, |s, _| {
            if s.last_checked != self.checked {
                s.last_checked = self.checked;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
            }
            s.anim_gen
        });

        let (on_bg, on_border, on_handle) = if self.emphasized {
            (theme.accent_default, theme.accent_default, theme.accent_fg)
        } else {
            (theme.gray_800, theme.gray_800, theme.gray_50)
        };
        let off_bg = theme.bg_panel;
        let off_border = theme.gray_500;
        let off_handle = theme.gray_700;

        let checked = self.checked;
        let animate = anim_gen > 0 && !reduced;

        let thumb = if animate {
            let thumb_id = ElementId::NamedChild(
                Box::new(self.id.clone()),
                format!("sp-sw-thumb-{anim_gen}").into(),
            );
            div()
                .absolute()
                .top(px(1.0))
                .size(px(10.0))
                .rounded_full()
                .with_animation(
                    thumb_id,
                    Animation::new(Duration::from_millis(FAST_MS)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if checked { t } else { 1.0 - t };
                        el.left(px(lerp(2.0, 14.0, p)))
                            .bg(color(lerp_color(off_handle, on_handle, p)))
                    },
                )
                .into_any_element()
        } else {
            div()
                .absolute()
                .top(px(1.0))
                .left(px(if checked { 14.0 } else { 2.0 }))
                .size(px(10.0))
                .rounded_full()
                .bg(color(if checked { on_handle } else { off_handle }))
                .into_any_element()
        };

        let mut track = div()
            .relative()
            .w(px(30.0))
            .h(px(16.0))
            .rounded_full()
            .border_2()
            .flex_shrink_0()
            .when(!animate, |d| {
                d.border_color(color(if checked { on_border } else { off_border }))
                    .when(checked, |d| d.bg(color(on_bg)))
            })
            .when(!self.disabled, |d| {
                let emphasized = self.emphasized;
                d.hover(move |s| {
                    if checked && emphasized {
                        s.bg(color(theme.accent_hover))
                            .border_color(color(theme.accent_hover))
                    } else if checked {
                        s.bg(color(theme.gray_900))
                            .border_color(color(theme.gray_900))
                    } else {
                        s.border_color(color(theme.gray_700))
                    }
                })
            })
            .child(thumb);

        let track_el = if animate {
            let track_id = ElementId::NamedChild(
                Box::new(self.id.clone()),
                format!("sp-sw-track-{anim_gen}").into(),
            );
            if self.label.is_none() {
                track = apply_focus_ring(track, &focus, self.disabled, theme, px(2.0));
            }
            track
                .with_animation(
                    track_id,
                    Animation::new(Duration::from_millis(FAST_MS)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if checked { t } else { 1.0 - t };
                        el.bg(color(lerp_color(off_bg, on_bg, p)))
                            .border_color(color(lerp_color(off_border, on_border, p)))
                    },
                )
                .into_any_element()
        } else {
            if self.label.is_none() {
                track = apply_focus_ring(track, &focus, self.disabled, theme, px(2.0));
            }
            track.into_any_element()
        };

        let mut root = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded_full()
            .flex_shrink_0();

        if self.label.is_some() {
            root = root.rounded(px(6.0));
            root = apply_focus_ring(root, &focus, self.disabled, theme, px(2.0));
        }

        if let Some(tip) = self.tooltip {
            root = root.tooltip(tip);
        }

        if self.disabled {
            root = root.opacity(0.56).cursor_default();
        } else {
            root = root.cursor_pointer();
            if let Some(cb) = self.on_change {
                let cb_click = Rc::clone(&cb);
                let cb_key = cb;
                let focus_click = focus.clone();
                root = root
                    .on_click(move |_, window, cx| {
                        window.focus(&focus_click);
                        cb_click(next_checked, window, cx);
                    })
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if !FocusGate::is_capturing(cx) && is_activate_key(ev) {
                            cx.stop_propagation();
                            cb_key(next_checked, window, cx);
                        }
                    });
            }
        }

        root = root.child(track_el);
        if let Some(label) = self.label {
            root = root.child(
                div()
                    .text_size(px(14.0))
                    .text_color(color(theme.gray_800))
                    .whitespace_nowrap()
                    .child(label),
            );
        }
        root
    }
}
