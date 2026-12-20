use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, Pixels, RenderOnce, ScrollHandle, SharedString, Window, deferred, div,
    ease_out_quint, prelude::*, px,
};

use super::button::ControlSize;
use super::focus::{FocusGate, apply_field_focus_ring, resolve_focus_handle, step_index};
use super::motion::MotionPrefs;
use crate::ui::icons::{check_icon, chevron_down_icon};
use crate::ui::theme::{Theme, color, metrics};

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type FooterClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Default)]
struct PickerState {
    open: bool,
    highlighted: usize,
    closed_at: Option<Instant>,
    scroll: ScrollHandle,
}

/// Spectrum dropdown picker (`sp-picker`) with internal `window.use_keyed_state` open/close
/// state, outside-click dismissal, and full keyboard navigation (`Enter`/`Space`/`ArrowUp`/
/// `ArrowDown`/`Home`/`End`/`Escape`).
#[derive(IntoElement)]
pub struct SpPicker {
    id: ElementId,
    options: Vec<SharedString>,
    selected_index: usize,
    placeholder: SharedString,
    size: ControlSize,
    min_width: Pixels,
    max_width: Option<Pixels>,
    menu_min_width: Option<Pixels>,
    menu_max_height: Pixels,
    align_left: bool,
    open_upward: bool,
    disabled: bool,
    full_width: bool,
    footer: Option<AnyElement>,
    footer_action: Option<(SharedString, FooterClickHandler)>,
    focus_handle: Option<FocusHandle>,
    on_select: Option<SelectHandler>,
}

impl SpPicker {
    pub fn new(id: impl Into<ElementId>, options: Vec<impl Into<SharedString>>) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected_index: 0,
            placeholder: crate::i18n::t("action-select"),
            size: ControlSize::Md,
            min_width: px(164.0),
            max_width: None,
            menu_min_width: None,
            menu_max_height: px(240.0),
            align_left: false,
            open_upward: false,
            disabled: false,
            full_width: false,
            footer: None,
            footer_action: None,
            focus_handle: None,
            on_select: None,
        }
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.selected_index = index;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn small(mut self) -> Self {
        self.size = ControlSize::Sm;
        self
    }

    pub fn min_w(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_w(mut self, width: Pixels) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn menu_min_w(mut self, width: Pixels) -> Self {
        self.menu_min_width = Some(width);
        self
    }

    pub fn menu_max_h(mut self, height: Pixels) -> Self {
        self.menu_max_height = height;
        self
    }

    pub fn align_left(mut self) -> Self {
        self.align_left = true;
        self
    }

    pub fn open_upward(mut self, upward: bool) -> Self {
        self.open_upward = upward;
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

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Adds a clickable footer action item below a divider that automatically closes the menu.
    pub fn footer_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.footer_action = Some((label.into(), Rc::new(handler)));
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let state_key = ElementId::NamedChild(Box::new(self.id.clone()), "sp-picker-state".into());
        let state = window.use_keyed_state(state_key, cx, |_, _| PickerState::default());

        let len = self.options.len();
        let selected_idx = self.selected_index.min(len.saturating_sub(1));
        let (is_open, highlighted_idx) = {
            let s = state.read(cx);
            (
                s.open && !self.disabled,
                s.highlighted.min(len.saturating_sub(1)),
            )
        };

        let current_label = self
            .options
            .get(selected_idx)
            .cloned()
            .unwrap_or_else(|| self.placeholder.clone());

        let (trigger_h, text_px, menu_offset) = match self.size {
            ControlSize::Sm => (metrics::CONTROL_H_SM, px(13.0), 32.0f32),
            ControlSize::Md => (metrics::CONTROL_H_MD, px(14.0), 36.0f32),
        };

        let mut trigger = div()
            .id(self.id.clone())
            .h(trigger_h)
            .min_w(self.min_width)
            .when_some(self.max_width, |d, mw| d.max_w(mw))
            .pl(px(12.0))
            .pr(px(10.0))
            .rounded(metrics::RADIUS_MD)
            .bg(color(theme.bg_control))
            .border_1()
            .border_color(color(if is_open {
                theme.focus_ring
            } else {
                theme.border_field
            }))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .text_size(text_px)
            .text_color(color(theme.gray_800))
            .when(self.full_width, |d| d.w_full())
            .when(!self.disabled, |d| {
                d.hover(move |s| {
                    s.border_color(color(theme.border_field_hover))
                        .bg(color(theme.bg_control_hover))
                })
            });

        trigger = apply_field_focus_ring(trigger, &focus, self.disabled, theme);

        if self.disabled {
            trigger = trigger.opacity(0.56).cursor_default();
        } else {
            let state_click = state.clone();
            let focus_click = focus.clone();
            trigger = trigger.cursor_pointer().on_click(move |_, window, cx| {
                window.focus(&focus_click);
                state_click.update(cx, |s, cx| {
                    let just_closed = s
                        .closed_at
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(180));
                    if s.open {
                        s.open = false;
                        s.closed_at = Some(Instant::now());
                    } else if !just_closed {
                        s.open = true;
                        s.highlighted = selected_idx;
                        s.scroll.scroll_to_item(selected_idx);
                    }
                    cx.notify();
                });
            });

            let state_key_ev = state.clone();
            let on_select_key = self.on_select.clone();
            let focus_key = focus.clone();
            trigger = trigger.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if FocusGate::is_capturing(cx) {
                    return;
                }
                let m = &ev.keystroke.modifiers;
                if m.control || m.alt || m.platform || m.function {
                    return;
                }
                let key = ev.keystroke.key.as_str();
                let open_now = state_key_ev.read(cx).open;
                if !open_now {
                    if matches!(key, "enter" | "space" | "down" | "up") {
                        cx.stop_propagation();
                        state_key_ev.update(cx, |s, cx| {
                            s.open = true;
                            s.highlighted = selected_idx;
                            s.scroll.scroll_to_item(selected_idx);
                            cx.notify();
                        });
                    }
                    return;
                }

                match key {
                    "escape" => {
                        cx.stop_propagation();
                        state_key_ev.update(cx, |s, cx| {
                            s.open = false;
                            s.closed_at = Some(Instant::now());
                            cx.notify();
                        });
                        window.focus(&focus_key);
                    }
                    "up" | "down" | "home" | "end" => {
                        cx.stop_propagation();
                        state_key_ev.update(cx, |s, cx| {
                            if let Some(next) = step_index(s.highlighted, len, key, true) {
                                s.highlighted = next;
                                s.scroll.scroll_to_item(next);
                                cx.notify();
                            }
                        });
                    }
                    "enter" | "space" => {
                        cx.stop_propagation();
                        let pick = state_key_ev.read(cx).highlighted.min(len.saturating_sub(1));
                        state_key_ev.update(cx, |s, cx| {
                            s.open = false;
                            s.closed_at = Some(Instant::now());
                            cx.notify();
                        });
                        if let Some(cb) = &on_select_key {
                            cb(pick, window, cx);
                        }
                        window.focus(&focus_key);
                    }
                    _ => {}
                }
            });
        }

        trigger = trigger
            .child(
                div()
                    .min_w(px(0.0))
                    .flex_1()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(current_label),
            )
            .child(chevron_down_icon(14.0, theme.text_secondary));

        let mut wrapper = div()
            .relative()
            .when(self.full_width, |d| d.w_full())
            .child(trigger);

        if is_open {
            let list_id =
                ElementId::NamedChild(Box::new(self.id.clone()), "sp-picker-list".into());
            let mut list = div()
                .id(list_id)
                .flex()
                .flex_col()
                .max_h(self.menu_max_height)
                .overflow_y_scroll()
                .track_scroll(&state.read(cx).scroll);

            for (idx, opt) in self.options.into_iter().enumerate() {
                let is_selected = idx == selected_idx;
                let is_highlighted = idx == highlighted_idx;
                let item_id = ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    format!("sp-picker-opt-{idx}").into(),
                );
                let state_pick = state.clone();
                let focus_pick = focus.clone();
                let on_select_pick = self.on_select.clone();

                let mut row = div()
                    .id(item_id)
                    .flex_shrink_0()
                    .h(px(32.0))
                    .px(px(10.0))
                    .rounded(metrics::RADIUS_SM)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .text_size(px(13.0))
                    .font_weight(if is_selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(color(if is_selected || is_highlighted {
                        theme.gray_900
                    } else {
                        theme.gray_800
                    }))
                    .when(is_highlighted, |d| d.bg(color(theme.bg_control_hover)))
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(color(theme.bg_control_hover))
                            .text_color(color(theme.gray_900))
                    })
                    .on_click(move |_, window, cx| {
                        state_pick.update(cx, |s, cx| {
                            s.open = false;
                            s.closed_at = Some(Instant::now());
                            cx.notify();
                        });
                        if let Some(cb) = &on_select_pick {
                            cb(idx, window, cx);
                        }
                        window.focus(&focus_pick);
                    })
                    .child(div().whitespace_nowrap().child(opt));

                if is_selected {
                    row = row.child(check_icon(14.0, theme.accent_default));
                }
                list = list.child(row);
            }

            let state_out = state.clone();
            let anim_id =
                ElementId::NamedChild(Box::new(self.id.clone()), "sp-picker-menu-in".into());
            let menu_w = self.menu_min_width.unwrap_or_else(|| self.min_width.max(px(184.0)));
            let mut menu = div()
                .occlude()
                .absolute()
                .when(self.align_left, |d| d.left_0())
                .when(!self.align_left, |d| d.right_0())
                .min_w(menu_w)
                .p(px(4.0))
                .rounded(metrics::RADIUS_MD)
                .bg(color(theme.bg_popover))
                .border_1()
                .border_color(color(theme.border_field))
                .shadow(theme.overlay_shadow())
                .on_mouse_down_out(move |_, _, cx| {
                    state_out.update(cx, |s, cx| {
                        if s.open {
                            s.open = false;
                            s.closed_at = Some(Instant::now());
                            cx.notify();
                        }
                    });
                })
                .child(list);

            if let Some((footer_label, footer_cb)) = self.footer_action {
                let footer_id = ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    "sp-picker-footer-action".into(),
                );
                let state_footer = state.clone();
                let focus_footer = focus.clone();
                menu = menu
                    .child(div().h(px(1.0)).my(px(4.0)).bg(color(theme.border_divider)))
                    .child(
                        div()
                            .id(footer_id)
                            .flex_shrink_0()
                            .h(px(32.0))
                            .px(px(10.0))
                            .rounded(metrics::RADIUS_SM)
                            .flex()
                            .items_center()
                            .text_size(px(13.0))
                            .text_color(color(theme.text_secondary))
                            .cursor_pointer()
                            .hover(move |s| {
                                s.bg(color(theme.bg_control_hover))
                                    .text_color(color(theme.gray_900))
                            })
                            .on_click(move |_, window, cx| {
                                state_footer.update(cx, |s, cx| {
                                    s.open = false;
                                    s.closed_at = Some(Instant::now());
                                    cx.notify();
                                });
                                footer_cb(window, cx);
                                window.focus(&focus_footer);
                            })
                            .child(footer_label),
                    );
            } else if let Some(footer) = self.footer {
                menu = menu
                    .child(div().h(px(1.0)).my(px(4.0)).bg(color(theme.border_divider)))
                    .child(footer);
            }

            let open_upward = self.open_upward;
            if MotionPrefs::reduced(cx) {
                let menu_static = if open_upward {
                    menu.bottom(px(menu_offset))
                } else {
                    menu.top(px(menu_offset))
                };
                wrapper = wrapper.child(deferred(menu_static).with_priority(1));
            } else {
                let menu_anim = menu.with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let pos = px(menu_offset - 5.0 * (1.0 - t));
                        if open_upward {
                            el.opacity(t).bottom(pos)
                        } else {
                            el.opacity(t).top(pos)
                        }
                    },
                );
                wrapper = wrapper.child(deferred(menu_anim).with_priority(1));
            }
        }

        wrapper
    }
}
