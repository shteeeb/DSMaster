use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent,
    RenderOnce, SharedString, Window, canvas, div, ease_out_quint, prelude::*, px,
};

use super::focus::{FocusGate, apply_focus_ring, resolve_focus_handle, step_index};
use super::motion::{BASE_MS, MotionPrefs, lerp};
use crate::ui::theme::{Theme, color, metrics};

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct SegSlideState {
    last_idx: usize,
    from_idx: usize,
    anim_gen: u64,
    container_x: Rc<Cell<f32>>,
    item_rects: Rc<RefCell<Vec<(f32, f32)>>>,
}

/// Spectrum segmented control (`sp-segmented`) with radiogroup keyboard support
/// (`ArrowLeft`/`ArrowRight`/`Home`/`End` move selection when focused).
#[derive(IntoElement)]
pub struct SpSegmentedControl {
    id: ElementId,
    options: Vec<SharedString>,
    selected_index: usize,
    disabled: bool,
    full_width: bool,
    focus_handle: Option<FocusHandle>,
    on_select: Option<SelectHandler>,
}

impl SpSegmentedControl {
    pub fn new(id: impl Into<ElementId>, options: Vec<impl Into<SharedString>>) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected_index: 0,
            disabled: false,
            full_width: false,
            focus_handle: None,
            on_select: None,
        }
    }

    pub fn selected(mut self, index: usize) -> Self {
        self.selected_index = index;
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

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpSegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let len = self.options.len();
        let selected_idx = self.selected_index.min(len.saturating_sub(1));

        let slide_key = ElementId::NamedChild(Box::new(self.id.clone()), "sp-seg-slide".into());
        let slide_state = window.use_keyed_state(slide_key, cx, |_, _| SegSlideState {
            last_idx: selected_idx,
            from_idx: selected_idx,
            anim_gen: 0,
            container_x: Rc::new(Cell::new(0.0)),
            item_rects: Rc::new(RefCell::new(vec![(0.0, 0.0); len])),
        });

        let (from_idx, slide_gen, container_x_rc, item_rects_rc) =
            slide_state.update(cx, |s, _| {
                if s.item_rects.borrow().len() != len {
                    s.item_rects.borrow_mut().resize(len, (0.0, 0.0));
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
                    Rc::clone(&s.item_rects),
                )
            });

        let c_x = container_x_rc.get();
        let rects = item_rects_rc.borrow();
        let to_rect = rects.get(selected_idx).copied().unwrap_or((0.0, 0.0));
        let from_rect = rects.get(from_idx).copied().unwrap_or(to_rect);
        drop(rects);
        let has_bounds = !reduced && to_rect.1 > 1.0;

        let mut group = div()
            .id(self.id.clone())
            .relative()
            .h(metrics::CONTROL_H_MD)
            .p(px(3.0))
            .rounded(metrics::RADIUS_MD)
            .bg(color(theme.gray_100))
            .border_1()
            .border_color(color(theme.border_divider))
            .flex()
            .items_center()
            .gap(px(2.0))
            .when(self.full_width, |d| d.w_full());

        group = apply_focus_ring(group, &focus, self.disabled, theme, px(1.0));

        // Track group origin.x so item bounds map cleanly to local coordinates.
        {
            let cx_store = Rc::clone(&container_x_rc);
            group = group.child(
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

        // True sliding active pill behind the segment labels once bounds have been measured.
        if has_bounds {
            // Both `container_x` (from inset_0) and `left(...)` are in the group's padding box.
            let to_x = (to_rect.0 - c_x).max(0.0);
            let to_w = to_rect.1;
            let from_x = if from_rect.1 > 1.0 {
                (from_rect.0 - c_x).max(0.0)
            } else {
                to_x
            };
            let from_w = if from_rect.1 > 1.0 { from_rect.1 } else { to_w };

            let pill_base = div()
                .absolute()
                .top(px(3.0))
                .h(px(24.0))
                .rounded(px(5.0))
                .bg(color(theme.gray_75))
                .border_1()
                .border_color(color(theme.border_divider))
                .shadow(theme.segmented_active_shadow());

            if slide_gen > 0 {
                let anim_id = ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    format!("sp-seg-pill-{slide_gen}").into(),
                );
                group = group.child(pill_base.with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(BASE_MS - 15))
                        .with_easing(ease_out_quint()),
                    move |el, t| {
                        el.left(px(lerp(from_x, to_x, t)))
                            .w(px(lerp(from_w, to_w, t)))
                    },
                ));
            } else {
                group = group.child(pill_base.left(px(to_x)).w(px(to_w)));
            }
        }

        if self.disabled {
            group = group.opacity(0.58);
        } else if let Some(cb) = self.on_select.as_ref() {
            let cb_key = Rc::clone(cb);
            group = group.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if FocusGate::is_capturing(cx) {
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

        for (idx, label) in self.options.into_iter().enumerate() {
            let is_selected = idx == selected_idx;
            let item_id =
                ElementId::NamedChild(Box::new(self.id.clone()), format!("seg-{idx}").into());
            let rect_store = Rc::clone(&item_rects_rc);
            let mut item = div()
                .id(item_id)
                .relative()
                .h(px(24.0))
                .px(px(10.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.0))
                .whitespace_nowrap()
                .when(self.full_width, |d| d.flex_1())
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
                );

            if is_selected {
                item = item
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.gray_900))
                    .when(!has_bounds, |d| {
                        d.bg(color(theme.gray_75))
                            .border_1()
                            .border_color(color(theme.border_divider))
                            .shadow(theme.segmented_active_shadow())
                    })
                    .when(has_bounds, |d| {
                        d.border_1().border_color(gpui::transparent_black())
                    });
            } else {
                item = item
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(theme.gray_700))
                    .when(!self.disabled, |d| {
                        d.hover(move |s| s.text_color(color(theme.gray_900)))
                    });
            }

            if self.disabled {
                item = item.cursor_default();
            } else {
                item = item.cursor_pointer();
                if let Some(cb) = self.on_select.as_ref() {
                    let cb_click = Rc::clone(cb);
                    let focus_click = focus.clone();
                    item = item.on_click(move |_, window, cx| {
                        window.focus(&focus_click);
                        cb_click(idx, window, cx);
                    });
                }
            }

            group = group.child(item.child(label));
        }

        group
    }
}
