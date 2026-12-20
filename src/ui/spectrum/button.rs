use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, RenderOnce,
    SharedString, Window, div, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle};
use crate::ui::theme::{Theme, color, metrics};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    Accent,
    #[default]
    Secondary,
    Negative,
    Quiet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlSize {
    Sm,
    #[default]
    Md,
}

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Spectrum pill button (`sp-btn`): Accent, Secondary (2px outline), Negative, or Quiet.
#[derive(IntoElement)]
pub struct SpButton {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ControlSize,
    icon: Option<AnyElement>,
    disabled: bool,
    full_width: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl SpButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ControlSize::Md,
            icon: None,
            disabled: false,
            full_width: false,
            focus_handle: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn accent(self) -> Self {
        self.variant(ButtonVariant::Accent)
    }

    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }

    pub fn negative(self) -> Self {
        self.variant(ButtonVariant::Negative)
    }

    pub fn quiet(self) -> Self {
        self.variant(ButtonVariant::Quiet)
    }

    pub fn small(mut self) -> Self {
        self.size = ControlSize::Sm;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn w_full(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);

        let (height, min_w, px_pad, text_px) = match self.size {
            ControlSize::Sm => (metrics::CONTROL_H_SM, px(64.0), px(12.0), px(13.0)),
            ControlSize::Md => (metrics::CONTROL_H_MD, px(72.0), px(14.0), px(14.0)),
        };

        let mut btn = div()
            .id(self.id)
            .h(height)
            .min_w(min_w)
            .px(px_pad)
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .text_size(text_px)
            .font_weight(FontWeight::BOLD)
            .line_height(px(14.0))
            .whitespace_nowrap()
            .flex_shrink_0()
            .when(self.full_width, |d| d.w_full());

        btn = match self.variant {
            ButtonVariant::Accent => btn
                .bg(color(theme.accent_default))
                .border_2()
                .border_color(color(theme.accent_default))
                .text_color(color(theme.accent_fg))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(color(theme.accent_hover))
                            .border_color(color(theme.accent_hover))
                    })
                    .active(move |s| {
                        s.bg(color(theme.accent_down))
                            .border_color(color(theme.accent_down))
                    })
                }),
            ButtonVariant::Secondary => btn
                .border_2()
                .border_color(color(theme.gray_500))
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(theme.bg_selected_subtle)
                            .border_color(color(theme.gray_700))
                            .text_color(color(theme.gray_900))
                    })
                    .active(move |s| s.bg(color(theme.bg_control_hover)))
                }),
            ButtonVariant::Negative => btn
                .bg(color(theme.danger_surface))
                .border_2()
                .border_color(color(theme.danger_border))
                .text_color(color(theme.negative))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(color(theme.danger_surface_hover))
                            .border_color(color(theme.negative))
                    })
                    .active(move |s| {
                        s.bg(color(theme.danger_border))
                            .border_color(color(theme.negative))
                    })
                }),
            ButtonVariant::Quiet => btn
                .border_2()
                .border_color(gpui::transparent_black())
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(theme.bg_selected_subtle)
                            .text_color(color(theme.gray_900))
                    })
                    .active(move |s| s.bg(color(theme.bg_control_hover)))
                }),
        };

        btn = apply_focus_ring(btn, &focus, self.disabled, theme, px(2.0));

        if self.disabled {
            btn = btn.opacity(0.56).cursor_default();
        } else {
            btn = btn.cursor_pointer();
            if let Some(cb) = self.on_click {
                let cb_click = Rc::clone(&cb);
                let cb_key = cb;
                btn = btn
                    .on_click(move |_, window, cx| {
                        cb_click(window, cx);
                    })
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
        btn.child(self.label)
    }
}
