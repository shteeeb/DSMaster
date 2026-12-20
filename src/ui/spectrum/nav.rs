use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, RenderOnce, SharedString, Window, div, ease_out_quint, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle};
use super::motion::{FAST_MS, MotionPrefs, lerp};
use crate::ui::theme::{Theme, color, metrics};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Spectrum side navigation item (`sp-nav-item`, 32px height, 8px radius, Space/Enter activation).
#[derive(IntoElement)]
pub struct SpNavItem {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    trailing: Option<AnyElement>,
    current: bool,
    soft_current: bool,
    show_indicator: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl SpNavItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            trailing: None,
            current: false,
            soft_current: false,
            show_indicator: true,
            disabled: false,
            focus_handle: None,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Lighter active styling for a parent section item whose child sub-page is active
    /// (crisp bold label without the full `gray_200` pill highlight).
    pub fn soft_current(mut self, soft: bool) -> Self {
        self.soft_current = soft;
        self
    }

    pub fn show_indicator(mut self, show: bool) -> Self {
        self.show_indicator = show;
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

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpNavItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);

        let nav_id = self.id.clone();
        let mut row = div()
            .id(self.id)
            .relative()
            .w_full()
            .h(metrics::CONTROL_H_MD)
            .px(px(12.0))
            .rounded(metrics::RADIUS_MD)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .text_size(px(14.0));

        if self.current {
            row = row
                .bg(color(theme.gray_200))
                .font_weight(FontWeight::BOLD)
                .text_color(color(theme.gray_900));
        } else if self.soft_current {
            row = row
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.gray_900))
                .when(!self.disabled, |d| {
                    d.hover(move |s| s.bg(theme.bg_selected_subtle))
                });
        } else {
            row = row
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(theme.bg_selected_subtle)
                            .text_color(color(theme.gray_900))
                    })
                });
        }

        if self.current && self.show_indicator {
            let indicator = div()
                .absolute()
                .left(px(0.0))
                .w(px(3.0))
                .rounded_full()
                .bg(color(theme.accent_default));
            if reduced {
                row = row.child(indicator.top(px(8.0)).h(px(16.0)));
            } else {
                let ind_id =
                    ElementId::NamedChild(Box::new(nav_id), "sp-nav-ind".into());
                row = row.child(indicator.with_animation(
                    ind_id,
                    Animation::new(Duration::from_millis(FAST_MS)).with_easing(ease_out_quint()),
                    |el, t| {
                        el.opacity(t)
                            .top(px(lerp(14.0, 8.0, t)))
                            .h(px(lerp(4.0, 16.0, t)))
                    },
                ));
            }
        }

        row = apply_focus_ring(row, &focus, self.disabled, theme, px(1.0));

        if self.disabled {
            row = row.opacity(0.56).cursor_default();
        } else {
            row = row.cursor_pointer();
            if let Some(cb) = self.on_click {
                let cb_click = Rc::clone(&cb);
                let cb_key = cb;
                let focus_click = focus.clone();
                row = row
                    .on_click(move |_, window, cx| {
                        window.focus(&focus_click);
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

        let mut left = div()
            .flex()
            .items_center()
            .flex_1()
            .gap(px(10.0))
            .min_w(px(0.0));
        if let Some(icon) = self.icon {
            left = left.child(icon);
        }
        left = left.child(div().whitespace_nowrap().child(self.label));
        row = row.child(left);

        if let Some(trailing) = self.trailing {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .child(trailing),
            );
        }
        row
    }
}
