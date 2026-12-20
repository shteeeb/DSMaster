use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, RenderOnce,
    SharedString, Window, div, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle};
use crate::ui::theme::{Theme, color, metrics};

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Spectrum flat workspace section surface (`sp-section`): `bg_panel`, `1px` `border_divider`,
/// `8px` radius, optional header title/subtitle/trailing action, and composable children.
#[derive(IntoElement)]
pub struct SpSection {
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl SpSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            subtitle: None,
            action: None,
            children: Vec::new(),
        }
    }

    pub fn untitled() -> Self {
        Self {
            title: None,
            subtitle: None,
            action: None,
            children: Vec::new(),
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    pub fn when_some<T>(self, opt: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match opt {
            Some(v) => f(self, v),
            None => self,
        }
    }
}

impl RenderOnce for SpSection {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let mut root = div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(14.0))
            .p(px(18.0))
            .rounded(metrics::RADIUS_MD)
            .bg(color(theme.bg_panel))
            .border_1()
            .border_color(color(theme.border_divider));

        if self.title.is_some() || self.action.is_some() {
            let mut heading_col = div().flex().flex_col().flex_1().min_w(px(0.0)).gap(px(2.0));
            if let Some(title) = self.title {
                heading_col = heading_col.child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(theme.gray_900))
                        .child(title),
                );
            }
            if let Some(sub) = self.subtitle {
                heading_col = heading_col.child(
                    div()
                        .text_size(px(13.0))
                        .text_color(color(theme.text_secondary))
                        .child(sub),
                );
            }

            let mut header = div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(heading_col);
            if let Some(action) = self.action {
                header = header.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .child(action),
                );
            }
            root = root.child(header);
        }

        root.children(self.children)
    }
}

/// Spectrum horizontal settings row: label + description on the left, control on the right.
#[derive(IntoElement)]
pub struct SpSettingRow {
    title: SharedString,
    description: Option<SharedString>,
    control: AnyElement,
}

impl SpSettingRow {
    pub fn new(title: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            description: None,
            control: control.into_any_element(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for SpSettingRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let mut label_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .gap(px(2.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(theme.gray_800))
                    .child(self.title),
            );
        if let Some(desc) = self.description {
            label_col = label_col.child(
                div()
                    .text_size(px(13.0))
                    .text_color(color(theme.text_muted))
                    .child(desc),
            );
        }

        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .py(px(4.0))
            .child(label_col)
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .child(self.control),
            )
    }
}

/// Spectrum selectable list row (`sp-list-row`, 36px tall, hover tint, selected border + fill,
/// Space/Enter activation).
#[derive(IntoElement)]
pub struct SpListRow {
    id: ElementId,
    label: SharedString,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    selected: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl SpListRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading: None,
            trailing: None,
            selected: false,
            disabled: false,
            focus_handle: None,
            on_click: None,
        }
    }

    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

impl RenderOnce for SpListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);

        let mut row = div()
            .id(self.id)
            .w_full()
            .h(metrics::LIST_ROW_H)
            .flex_shrink_0()
            .px(px(12.0))
            .rounded(metrics::RADIUS_SM)
            .border_1()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .text_size(px(13.0));

        if self.selected {
            row = row
                .bg(color(theme.gray_200))
                .border_color(color(theme.border_field))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.gray_900));
        } else {
            row = row
                .border_color(gpui::transparent_black())
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.gray_800))
                .when(!self.disabled, |d| {
                    d.hover(move |s| {
                        s.bg(theme.bg_selected_subtle)
                            .text_color(color(theme.gray_900))
                    })
                });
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
            .gap(px(8.0))
            .min_w(px(0.0));
        if let Some(leading) = self.leading {
            left = left.child(leading);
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

/// 1px structural hairline divider (`border_divider`), horizontal or vertical.
#[derive(IntoElement)]
pub struct SpDivider {
    vertical: bool,
}

impl SpDivider {
    pub fn horizontal() -> Self {
        Self { vertical: false }
    }

    pub fn vertical() -> Self {
        Self { vertical: true }
    }
}

impl RenderOnce for SpDivider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        if self.vertical {
            div()
                .w(px(1.0))
                .h_full()
                .flex_shrink_0()
                .bg(color(theme.border_divider))
        } else {
            div()
                .w_full()
                .h(px(1.0))
                .flex_shrink_0()
                .bg(color(theme.border_divider))
        }
    }
}
