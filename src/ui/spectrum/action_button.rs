use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, AnyView, App, ElementId, FocusHandle, FontWeight,
    IntoElement, KeyDownEvent, RenderOnce, SharedString, Window, div, ease_out_quint, prelude::*,
    px,
};

use super::button::ControlSize;
use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle};
use super::motion::{MotionPrefs, lerp_color};
use crate::ui::theme::{Theme, color, color_alpha, metrics};

struct ActionToggleState {
    last_selected: bool,
    anim_gen: u64,
}

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type TooltipBuilder = Box<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GroupPosition {
    Solo,
    First,
    Middle,
    Last,
}

/// Compact Spectrum action button (`sp-action-btn`): toggleable (`selected`), bordered or quiet.
#[derive(IntoElement)]
pub struct SpActionButton {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<AnyElement>,
    selected: bool,
    quiet: bool,
    disabled: bool,
    size: ControlSize,
    group_pos: GroupPosition,
    focus_handle: Option<FocusHandle>,
    tooltip: Option<TooltipBuilder>,
    on_click: Option<ClickHandler>,
}

impl SpActionButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            selected: false,
            quiet: false,
            disabled: false,
            size: ControlSize::Md,
            group_pos: GroupPosition::Solo,
            focus_handle: None,
            tooltip: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = ControlSize::Sm;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let btn_id = self.id.clone();

        let toggle_key = ElementId::NamedChild(Box::new(btn_id.clone()), "sp-act-tog".into());
        let toggle_state = window.use_keyed_state(toggle_key, cx, |_, _| ActionToggleState {
            last_selected: self.selected,
            anim_gen: 0,
        });
        let toggle_gen = toggle_state.update(cx, |s, _| {
            if s.last_selected != self.selected {
                s.last_selected = self.selected;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
            }
            s.anim_gen
        });

        let (height, pad_x, text_px) = match self.size {
            ControlSize::Sm => (metrics::CONTROL_H_SM, px(10.0), px(13.0)),
            ControlSize::Md => (metrics::CONTROL_H_MD, px(12.0), px(14.0)),
        };

        let mut btn = div()
            .id(self.id)
            .relative()
            .h(height)
            .px(if self.label.is_some() { pad_x } else { px(8.0) })
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .text_size(text_px)
            .font_weight(if self.selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .whitespace_nowrap()
            .flex_shrink_0();

        btn = match self.group_pos {
            GroupPosition::Solo => btn.border_1().rounded(metrics::RADIUS_MD),
            GroupPosition::First => btn.border_1().rounded_l(metrics::RADIUS_MD),
            GroupPosition::Middle => btn.border_t_1().border_b_1().border_r_1(),
            GroupPosition::Last => btn
                .border_t_1()
                .border_b_1()
                .border_r_1()
                .rounded_r(metrics::RADIUS_MD),
        };

        let sel_bg = lerp_color(
            theme.gray_200,
            theme.accent_default,
            if theme.is_dark { 0.16 } else { 0.12 },
        );
        let sel_bg_hover = lerp_color(
            theme.gray_300,
            theme.accent_default,
            if theme.is_dark { 0.22 } else { 0.16 },
        );
        let sel_bg_active = lerp_color(
            theme.gray_200,
            theme.accent_default,
            if theme.is_dark { 0.28 } else { 0.22 },
        );
        let sel_border = lerp_color(
            theme.border_field_hover,
            theme.accent_default,
            if theme.is_dark { 0.78 } else { 0.72 },
        );

        if self.selected {
            btn = btn
                .bg(color(sel_bg))
                .border_color(color(sel_border))
                .text_color(color(theme.gray_900))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(color(sel_bg_hover))
                            .border_color(color(theme.accent_default))
                    })
                    .active(move |s| {
                        s.bg(color(sel_bg_active))
                            .border_color(color(theme.accent_default))
                    })
                });
        } else if self.quiet {
            btn = btn
                .border_color(gpui::transparent_black())
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(theme.bg_selected_subtle)
                            .text_color(color(theme.gray_900))
                    })
                    .active(move |s| s.bg(color(theme.bg_control_hover)))
                });
        } else {
            btn = btn
                .bg(color(theme.bg_control))
                .border_color(color(theme.border_field))
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(color(theme.bg_control_hover))
                            .border_color(color(theme.border_field_hover))
                            .text_color(color(theme.gray_900))
                    })
                    .active(move |s| {
                        s.bg(color(theme.gray_300))
                            .border_color(color(theme.border_field_hover))
                    })
                });
        }

        btn = apply_focus_ring(btn, &focus, self.disabled, theme, px(1.0));
        if let Some(tip) = self.tooltip {
            btn = btn.tooltip(tip);
        }

        if self.disabled {
            btn = btn.opacity(0.56).cursor_default();
        } else {
            btn = btn.cursor_pointer();
            if let Some(cb) = self.on_click {
                let cb_click = Rc::clone(&cb);
                let cb_key = cb;
                btn = btn
                    .on_click(move |_, window, cx| cb_click(window, cx))
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if !FocusGate::is_capturing(cx) && is_activate_key(ev) {
                            cx.stop_propagation();
                            cb_key(window, cx);
                        }
                    });
            }
        }

        if let Some(icon) = self.icon {
            btn = btn.child(icon);
        }
        if let Some(label) = self.label {
            btn = btn.child(label);
        }

        if toggle_gen > 0 && !reduced {
            let selected = self.selected;
            let quiet = self.quiet;
            let anim_id = ElementId::NamedChild(
                Box::new(btn_id),
                format!("sp-act-anim-{toggle_gen}").into(),
            );
            btn.with_animation(
                anim_id,
                Animation::new(Duration::from_millis(120)).with_easing(ease_out_quint()),
                move |el, t| {
                    let p = if selected { t } else { 1.0 - t };
                    let text_col = lerp_color(theme.gray_800, theme.gray_900, p);
                    if quiet {
                        let a = (p * 255.0).round().clamp(0.0, 255.0) as u8;
                        el.bg(color_alpha(sel_bg, a))
                            .border_color(color_alpha(sel_border, a))
                            .text_color(color(text_col))
                    } else {
                        let bg_col = lerp_color(theme.bg_control, sel_bg, p);
                        let bd_col = lerp_color(theme.border_field, sel_border, p);
                        el.bg(color(bg_col))
                            .border_color(color(bd_col))
                            .text_color(color(text_col))
                    }
                },
            )
            .into_any_element()
        } else {
            btn.into_any_element()
        }
    }
}

/// Joined row of [`SpActionButton`]s with collapsed shared borders (`sp-action-group`).
#[derive(IntoElement)]
pub struct SpActionGroup {
    buttons: Vec<SpActionButton>,
}

impl SpActionGroup {
    pub fn new() -> Self {
        Self {
            buttons: Vec::new(),
        }
    }

    pub fn child(mut self, button: SpActionButton) -> Self {
        self.buttons.push(button);
        self
    }

    pub fn children(mut self, buttons: impl IntoIterator<Item = SpActionButton>) -> Self {
        self.buttons.extend(buttons);
        self
    }
}

impl Default for SpActionGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for SpActionGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let len = self.buttons.len();
        if len > 1 {
            for (i, btn) in self.buttons.iter_mut().enumerate() {
                btn.group_pos = if i == 0 {
                    GroupPosition::First
                } else if i + 1 == len {
                    GroupPosition::Last
                } else {
                    GroupPosition::Middle
                };
            }
        }
        let mut row = div().flex().flex_row().items_center().flex_shrink_0();
        for btn in self.buttons {
            row = row.child(btn.render(window, cx));
        }
        row
    }
}
