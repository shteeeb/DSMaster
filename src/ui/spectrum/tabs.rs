use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent,
    RenderOnce, SharedString, Window, canvas, div, ease_out_quint, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, resolve_focus_handle, step_index};
use super::motion::{BASE_MS, MotionPrefs, lerp};
use crate::ui::theme::{Theme, color};

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct TabsSlideState {
    last_idx: usize,
    from_idx: usize,
    anim_gen: u64,
    container_x: Rc<Cell<f32>>,
    tab_rects: Rc<RefCell<Vec<(f32, f32)>>>,
}

#[derive(Clone)]
pub struct SpTabItem {
    pub label: SharedString,
    pub attention: bool,
}

impl SpTabItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            attention: false,
        }
    }

    pub fn attention(mut self, attention: bool) -> Self {
        self.attention = attention;
        self
    }
}

/// Spectrum underlined horizontal tab strip with optional attention dot badges and full
/// keyboard navigation (`ArrowLeft`/`ArrowRight`/`Home`/`End` + focus ring).
#[derive(IntoElement)]
pub struct SpTabs {
    id: ElementId,
    items: Vec<SpTabItem>,
    selected_index: usize,
    focus_handle: Option<FocusHandle>,
    on_select: Option<SelectHandler>,
}

impl SpTabs {
    pub fn new(id: impl Into<ElementId>, items: Vec<SpTabItem>) -> Self {
        Self {
            id: id.into(),
            items,
            selected_index: 0,
            focus_handle: None,
            on_select: None,
        }
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.selected_index = index;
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

impl RenderOnce for SpTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let len = self.items.len();
        let selected_idx = self.selected_index.min(len.saturating_sub(1));

        let slide_key = ElementId::NamedChild(Box::new(self.id.clone()), "sp-tabs-slide".into());
        let slide_state = window.use_keyed_state(slide_key, cx, |_, _| TabsSlideState {
            last_idx: selected_idx,
            from_idx: selected_idx,
            anim_gen: 0,
            container_x: Rc::new(Cell::new(0.0)),
            tab_rects: Rc::new(RefCell::new(vec![(0.0, 0.0); len])),
        });
        let (from_idx, slide_gen, container_x_rc, tab_rects_rc) =
            slide_state.update(cx, |s, _| {
                if s.tab_rects.borrow().len() != len {
                    s.tab_rects.borrow_mut().resize(len, (0.0, 0.0));
                }
                if s.last_idx != selected_idx {
                    s.from_idx = s.last_idx;
                    s.last_idx = selected_idx;
                    s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
                }
                (
                    s.from_idx.min(len.saturating_sub(1)),
                    s.anim_gen,
                    Rc::clone(&s.container_x),
                    Rc::clone(&s.tab_rects),
                )
            });

        let c_x = container_x_rc.get();
        let rects = tab_rects_rc.borrow();
        let to_rect = rects.get(selected_idx).copied().unwrap_or((0.0, 0.0));
        let from_rect = rects.get(from_idx).copied().unwrap_or(to_rect);
        drop(rects);
        let has_bounds = !reduced && to_rect.1 > 1.0;

        let mut strip = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(20.0))
            .border_b_1()
            .border_color(color(theme.border_divider))
            .rounded(px(4.0));

        strip = apply_focus_ring(strip, &focus, false, theme, px(1.0));

        {
            let cx_store = Rc::clone(&container_x_rc);
            strip = strip.child(
                div().absolute().inset_0().child(
                    canvas(
                        move |bounds, _, _| {
                            cx_store.set(f32::from(bounds.origin.x));
                        },
                        |_, _, _, _| {},
                    )
                    .size_full(),
                ),
            );
        }

        if let Some(cb) = self.on_select.as_ref() {
            let cb_key = Rc::clone(cb);
            strip = strip.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if FocusGate::is_capturing(cx) {
                    return;
                }
                let m = &ev.keystroke.modifiers;
                if m.control || m.alt || m.platform || m.function {
                    return;
                }
                if let Some(next) = step_index(selected_idx, len, ev.keystroke.key.as_str(), true) {
                    cx.stop_propagation();
                    if next != selected_idx {
                        cb_key(next, window, cx);
                    }
                }
            });
        }

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_selected = idx == selected_idx;
            let tab_id =
                ElementId::NamedChild(Box::new(self.id.clone()), format!("tab-{idx}").into());
            let rect_store = Rc::clone(&tab_rects_rc);

            let mut tab = div()
                .id(tab_id)
                .relative()
                .h(px(36.0))
                .mb(px(-1.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .border_b_2()
                .border_color(if is_selected && !has_bounds {
                    color(theme.accent_default)
                } else {
                    gpui::transparent_black().into()
                })
                .text_size(px(14.0))
                .font_weight(if is_selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(color(if is_selected {
                    theme.gray_900
                } else {
                    theme.gray_700
                }))
                .whitespace_nowrap()
                .cursor_pointer()
                .hover(move |s| s.text_color(color(theme.gray_900)))
                .child(
                    div().absolute().inset_0().child(
                        canvas(
                            move |bounds, _, _| {
                                if let Some(slot) = rect_store.borrow_mut().get_mut(idx) {
                                    *slot = (f32::from(bounds.origin.x), f32::from(bounds.size.width));
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .size_full(),
                    ),
                )
                .child(item.label);

            if item.attention {
                tab = tab.child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(color(theme.notice))
                        .flex_shrink_0(),
                );
            }

            if let Some(cb) = self.on_select.as_ref() {
                let cb_click = Rc::clone(cb);
                let focus_click = focus.clone();
                tab = tab.on_click(move |_, window, cx| {
                    window.focus(&focus_click);
                    cb_click(idx, window, cx);
                });
            }

            strip = strip.child(tab);
        }

        // True sliding 2px Glacial Teal underline bar once bounds are measured.
        if has_bounds {
            let to_x = (to_rect.0 - c_x).max(0.0);
            let to_w = to_rect.1;
            let from_x = if from_rect.1 > 1.0 {
                (from_rect.0 - c_x).max(0.0)
            } else {
                to_x
            };
            let from_w = if from_rect.1 > 1.0 { from_rect.1 } else { to_w };

            let bar = div()
                .absolute()
                .bottom(px(-1.0))
                .h(px(2.0))
                .rounded_full()
                .bg(color(theme.accent_default));

            if slide_gen > 0 {
                let anim_id = ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    format!("sp-tabs-bar-{slide_gen}").into(),
                );
                strip = strip.child(bar.with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(BASE_MS)).with_easing(ease_out_quint()),
                    move |el, t| {
                        el.left(px(lerp(from_x, to_x, t)))
                            .w(px(lerp(from_w, to_w, t)))
                    },
                ));
            } else {
                strip = strip.child(bar.left(px(to_x)).w(px(to_w)));
            }
        }

        strip
    }
}
