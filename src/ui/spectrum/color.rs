use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, BoxShadow, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, RenderOnce, Window, canvas, div,
    ease_out_quint, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
};

use super::focus::{FocusGate, apply_focus_ring, is_activate_key, resolve_focus_handle, step_ratio};
use super::motion::{MotionPrefs, lerp, lerp_color};
use crate::ui::theme::{
    Theme, color, color_alpha, hsla_alpha, hsv_to_rgb, metrics, rgb_to_u32,
};
use crate::ui::widgets::SLIDER_SLOTS;

struct ColorAreaAnimState {
    last_dragging: bool,
    grip_gen: u64,
    last_sv: (f32, f32),
    from_sv: (f32, f32),
    pos_gen: u64,
    glide_active: bool,
}

struct ColorSliderAnimState {
    last_dragging: bool,
    grip_gen: u64,
    last_ratio: f32,
    from_ratio: f32,
    ratio_gen: u64,
    glide_active: bool,
}

struct SwatchSelState {
    last_selected: bool,
    anim_gen: u64,
}

struct ColorPreviewState {
    last_hex: u32,
    from_hex: u32,
    anim_gen: u64,
    blend_active: bool,
}

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
type SvStepHandler = Rc<dyn Fn(f32, f32, &mut Window, &mut App)>;
type RatioHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type SliderBoundsStore = Rc<RefCell<[Bounds<Pixels>; SLIDER_SLOTS]>>;

/// Spectrum 2D HSV Saturation × Value ColorArea (`sp-color-area`) with hollow circular handle,
/// bounds capture for window-level drag, and Arrow-key 2D nudging (1% / 5% with Shift).
#[derive(IntoElement)]
pub struct SpColorArea {
    id: ElementId,
    hue: f32,
    saturation: f32,
    value: f32,
    width: Pixels,
    height: Pixels,
    dragging: bool,
    disabled: bool,
    bounds_store: Option<Rc<RefCell<Bounds<Pixels>>>>,
    focus_handle: Option<FocusHandle>,
    on_mouse_down: Option<MouseDownHandler>,
    on_keyboard_change: Option<SvStepHandler>,
}

impl SpColorArea {
    pub fn new(id: impl Into<ElementId>, hue: f32, saturation: f32, value: f32) -> Self {
        Self {
            id: id.into(),
            hue,
            saturation: saturation.clamp(0.0, 1.0),
            value: value.clamp(0.0, 1.0),
            width: px(216.0),
            height: px(162.0),
            dragging: false,
            disabled: false,
            bounds_store: None,
            focus_handle: None,
            on_mouse_down: None,
            on_keyboard_change: None,
        }
    }

    pub fn dimensions(mut self, width: Pixels, height: Pixels) -> Self {
        self.width = width;
        self.height = height;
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

    pub fn bounds_store(mut self, store: Rc<RefCell<Bounds<Pixels>>>) -> Self {
        self.bounds_store = Some(store);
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
        handler: impl Fn(f32, f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_keyboard_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SpColorArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let pure_hue = rgb_to_u32(hsv_to_rgb(self.hue, 1.0, 1.0));
        let current_hex = rgb_to_u32(hsv_to_rgb(self.hue, self.saturation, self.value));
        let s = self.saturation;
        let v = self.value;
        let area_id = self.id.clone();

        let anim_key = ElementId::NamedChild(Box::new(area_id.clone()), "sp-ca-anim".into());
        let anim_state = window.use_keyed_state(anim_key, cx, |_, _| ColorAreaAnimState {
            last_dragging: self.dragging,
            grip_gen: 0,
            last_sv: (s, v),
            from_sv: (s, v),
            pos_gen: 0,
            glide_active: false,
        });
        let (grip_gen, from_sv, pos_gen, glide_active) = anim_state.update(cx, |st, _| {
            if st.last_dragging != self.dragging {
                st.last_dragging = self.dragging;
                st.grip_gen = st.grip_gen.wrapping_add(1).max(1);
            }
            if self.dragging {
                st.last_sv = (s, v);
                st.from_sv = (s, v);
                st.glide_active = false;
            } else if (s - st.last_sv.0).abs() > 0.004 || (v - st.last_sv.1).abs() > 0.004 {
                st.from_sv = st.last_sv;
                st.last_sv = (s, v);
                st.pos_gen = st.pos_gen.wrapping_add(1).max(1);
                st.glide_active = true;
            }
            (st.grip_gen, st.from_sv, st.pos_gen, st.glide_active)
        });
        let use_pos_glide = !reduced && !self.dragging && glide_active && pos_gen > 0;

        let handle_shadow = vec![
            BoxShadow {
                color: hsla_alpha(0x000000, 0xA6),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
            },
            BoxShadow {
                color: hsla_alpha(0x000000, 0x72),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(6.0),
                spread_radius: px(0.0),
            },
        ];

        let mut pad = div()
            .id(self.id)
            .relative()
            .w(self.width)
            .h(self.height)
            .flex_shrink_0()
            .rounded(metrics::RADIUS_SM)
            .child(
                div()
                    .relative()
                    .size_full()
                    .rounded(metrics::RADIUS_SM)
                    .border_1()
                    .border_color(color(theme.border_field))
                    .overflow_hidden()
                    .child(div().absolute().inset_0().bg(linear_gradient(
                        90.0,
                        linear_color_stop(color(0xFFFFFF), 0.0),
                        linear_color_stop(color(pure_hue), 1.0),
                    )))
                    .child(div().absolute().inset_0().bg(linear_gradient(
                        180.0,
                        linear_color_stop(color_alpha(0x000000, 0x00), 0.0),
                        linear_color_stop(color_alpha(0x000000, 0xFF), 1.0),
                    ))),
            );

        if let Some(store) = self.bounds_store {
            pad = pad.child(
                div().absolute().inset_0().child(
                    canvas(
                        move |bounds, _, _| {
                            *store.borrow_mut() = bounds;
                        },
                        |_, _, _, _| {},
                    )
                    .size_full(),
                ),
            );
        }

        let mut handle = div()
            .rounded_full()
            .bg(color(current_hex))
            .border_color(color(0xFFFFFF))
            .shadow(handle_shadow);

        handle = apply_focus_ring(handle, &focus, self.disabled, theme, px(2.0));

        let handle_el = if grip_gen > 0 && !reduced {
            let dragging = self.dragging;
            let grip_id = ElementId::NamedChild(
                Box::new(area_id.clone()),
                format!("sp-ca-grip-{grip_gen}").into(),
            );
            handle
                .with_animation(
                    grip_id,
                    Animation::new(Duration::from_millis(110)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if dragging { t } else { 1.0 - t };
                        let sz = lerp(18.0, 22.0, p);
                        let half = -sz * 0.5;
                        el.size(px(sz))
                            .ml(px(half))
                            .mt(px(half))
                            .border(px(lerp(2.0, 3.5, p)))
                    },
                )
                .into_any_element()
        } else {
            let (sz, bd) = if self.dragging {
                (22.0, 3.5)
            } else {
                (18.0, 2.0)
            };
            handle
                .size(px(sz))
                .ml(px(-sz * 0.5))
                .mt(px(-sz * 0.5))
                .border(px(bd))
                .into_any_element()
        };

        let handle_pos = if use_pos_glide {
            let pos_id = ElementId::NamedChild(
                Box::new(area_id),
                format!("sp-ca-pos-{pos_gen}").into(),
            );
            div()
                .absolute()
                .child(handle_el)
                .with_animation(
                    pos_id,
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let cs = lerp(from_sv.0, s, t);
                        let cv = lerp(from_sv.1, v, t);
                        el.left(relative(cs)).top(relative(1.0 - cv))
                    },
                )
                .into_any_element()
        } else {
            div()
                .absolute()
                .left(relative(s))
                .top(relative(1.0 - v))
                .child(handle_el)
                .into_any_element()
        };
        pad = pad.child(handle_pos);

        if self.disabled {
            pad = pad.opacity(0.56).cursor_default();
        } else {
            pad = pad.cursor_pointer();
            let focus_md = focus.clone();
            if let Some(md) = self.on_mouse_down {
                pad = pad.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    window.focus(&focus_md);
                    md(ev, window, cx);
                });
            }
            if let Some(on_kb) = self.on_keyboard_change {
                pad = pad.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if FocusGate::is_capturing(cx) {
                        return;
                    }
                    let m = &ev.keystroke.modifiers;
                    if m.control || m.alt || m.platform || m.function {
                        return;
                    }
                    let step = if m.shift { 0.05 } else { 0.01 };
                    let (ns, nv) = match ev.keystroke.key.as_str() {
                        "left" => ((s - step).clamp(0.0, 1.0), v),
                        "right" => ((s + step).clamp(0.0, 1.0), v),
                        "up" => (s, (v + step).clamp(0.0, 1.0)),
                        "down" => (s, (v - step).clamp(0.0, 1.0)),
                        _ => return,
                    };
                    cx.stop_propagation();
                    on_kb(ns, nv, window, cx);
                });
            }
        }

        pad
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ColorSliderTrack {
    Hue,
    Gradient { min_hex: u32, max_hex: u32, thumb_hex: u32 },
}

/// Spectrum Color Slider (`sp-color-slider`): full-spectrum Hue bar or single-channel RGB gradient
/// with bounds capture and keyboard stepping (`ArrowLeft`/`ArrowRight`/`Shift`/`Home`/`End`).
#[derive(IntoElement)]
pub struct SpColorSlider {
    id: ElementId,
    ratio: f32,
    track: ColorSliderTrack,
    dragging: bool,
    disabled: bool,
    bounds_slot: Option<(usize, SliderBoundsStore)>,
    focus_handle: Option<FocusHandle>,
    on_mouse_down: Option<MouseDownHandler>,
    on_keyboard_change: Option<RatioHandler>,
}

impl SpColorSlider {
    pub fn hue(id: impl Into<ElementId>, hue_deg: f32) -> Self {
        Self {
            id: id.into(),
            ratio: (hue_deg.rem_euclid(360.0) / 360.0).clamp(0.0, 1.0),
            track: ColorSliderTrack::Hue,
            dragging: false,
            disabled: false,
            bounds_slot: None,
            focus_handle: None,
            on_mouse_down: None,
            on_keyboard_change: None,
        }
    }

    pub fn channel(
        id: impl Into<ElementId>,
        ratio: f32,
        min_hex: u32,
        max_hex: u32,
        thumb_hex: u32,
    ) -> Self {
        Self {
            id: id.into(),
            ratio: ratio.clamp(0.0, 1.0),
            track: ColorSliderTrack::Gradient {
                min_hex,
                max_hex,
                thumb_hex,
            },
            dragging: false,
            disabled: false,
            bounds_slot: None,
            focus_handle: None,
            on_mouse_down: None,
            on_keyboard_change: None,
        }
    }

    pub fn dragging(mut self, dragging: bool) -> Self {
        self.dragging = dragging;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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
}

impl RenderOnce for SpColorSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let ratio = self.ratio.clamp(0.0, 1.0);
        let slider_id = self.id.clone();

        let anim_key = ElementId::NamedChild(Box::new(slider_id.clone()), "sp-cs-anim".into());
        let anim_state = window.use_keyed_state(anim_key, cx, |_, _| ColorSliderAnimState {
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

        let (track_el, thumb_hex) = match self.track {
            ColorSliderTrack::Hue => {
                let segments: [(u32, u32); 6] = [
                    (0xFF0000, 0xFFFF00),
                    (0xFFFF00, 0x00FF00),
                    (0x00FF00, 0x00FFFF),
                    (0x00FFFF, 0x0000FF),
                    (0x0000FF, 0xFF00FF),
                    (0xFF00FF, 0xFF0000),
                ];
                let mut bar = div()
                    .w_full()
                    .h(px(14.0))
                    .rounded(metrics::RADIUS_XS)
                    .border_1()
                    .border_color(color(theme.border_field))
                    .overflow_hidden()
                    .flex();
                for (c0, c1) in segments {
                    bar = bar.child(div().flex_1().h_full().bg(linear_gradient(
                        90.0,
                        linear_color_stop(color(c0), 0.0),
                        linear_color_stop(color(c1), 1.0),
                    )));
                }
                (bar, rgb_to_u32(hsv_to_rgb(ratio * 360.0, 1.0, 1.0)))
            }
            ColorSliderTrack::Gradient {
                min_hex,
                max_hex,
                thumb_hex,
            } => {
                let bar = div()
                    .w_full()
                    .h(px(12.0))
                    .rounded(metrics::RADIUS_XS)
                    .border_1()
                    .border_color(color(theme.border_field))
                    .overflow_hidden()
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(color(min_hex), 0.0),
                        linear_color_stop(color(max_hex), 1.0),
                    ));
                (bar, thumb_hex)
            }
        };

        let mut root = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(24.0))
            .rounded(metrics::RADIUS_XS);

        if let Some((slot, store)) = self.bounds_slot {
            root = root.child(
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

        let mut thumb = div()
            .rounded_full()
            .bg(color(thumb_hex))
            .border_color(color(0xFFFFFF))
            .shadow(theme.overlay_shadow());
        thumb = apply_focus_ring(thumb, &focus, self.disabled, theme, px(2.0));

        let thumb_el = if grip_gen > 0 && !reduced {
            let dragging = self.dragging;
            let grip_id = ElementId::NamedChild(
                Box::new(slider_id.clone()),
                format!("sp-cs-grip-{grip_gen}").into(),
            );
            thumb
                .with_animation(
                    grip_id,
                    Animation::new(Duration::from_millis(110)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if dragging { t } else { 1.0 - t };
                        let sz = lerp(18.0, 21.0, p);
                        el.size(px(sz))
                            .ml(px(-sz * 0.5))
                            .border(px(lerp(2.0, 3.5, p)))
                    },
                )
                .into_any_element()
        } else {
            let (sz, bd) = if self.dragging {
                (21.0, 3.5)
            } else {
                (18.0, 2.0)
            };
            thumb
                .size(px(sz))
                .ml(px(-sz * 0.5))
                .border(px(bd))
                .into_any_element()
        };

        let thumb_pos = if use_ratio_glide {
            let pos_id = ElementId::NamedChild(
                Box::new(slider_id),
                format!("sp-cs-pos-{ratio_gen}").into(),
            );
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(thumb_el)
                .with_animation(
                    pos_id,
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

        root = root.child(track_el).child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(9.0))
                .right(px(9.0))
                .flex()
                .items_center()
                .child(thumb_pos),
        );

        if self.disabled {
            root = root.opacity(0.56).cursor_default();
        } else {
            root = root.cursor_pointer();
            let focus_md = focus.clone();
            if let Some(md) = self.on_mouse_down {
                root = root.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    window.focus(&focus_md);
                    md(ev, window, cx);
                });
            }
            if let Some(on_kb) = self.on_keyboard_change {
                root = root.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if FocusGate::is_capturing(cx) {
                        return;
                    }
                    let m = &ev.keystroke.modifiers;
                    if m.control || m.alt || m.platform || m.function {
                        return;
                    }
                    if let Some(next) = step_ratio(ratio, 0.01, ev.keystroke.key.as_str(), m.shift)
                    {
                        cx.stop_propagation();
                        on_kb(next, window, cx);
                    }
                });
            }
        }

        root
    }
}

/// Spectrum selectable color swatch (`sp-swatch`, 24×24px, 4px radius, double-ring selected state).
#[derive(IntoElement)]
pub struct SpSwatch {
    id: ElementId,
    hex: u32,
    selected: bool,
    disabled: bool,
    size_px: f32,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl SpSwatch {
    pub fn new(id: impl Into<ElementId>, hex: u32) -> Self {
        Self {
            id: id.into(),
            hex,
            selected: false,
            disabled: false,
            size_px: 24.0,
            focus_handle: None,
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn size_px(mut self, size_px: f32) -> Self {
        self.size_px = size_px;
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

impl RenderOnce for SpSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let focus = resolve_focus_handle(&self.id, self.focus_handle, window, cx);
        let swatch_id = self.id.clone();

        let sel_key = ElementId::NamedChild(Box::new(swatch_id.clone()), "sp-sw-sel".into());
        let sel_state = window.use_keyed_state(sel_key, cx, |_, _| SwatchSelState {
            last_selected: self.selected,
            anim_gen: 0,
        });
        let sel_gen = sel_state.update(cx, |s, _| {
            if s.last_selected != self.selected {
                s.last_selected = self.selected;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
            }
            s.anim_gen
        });

        let mut swatch = div()
            .id(self.id)
            .size(px(self.size_px))
            .rounded(metrics::RADIUS_XS)
            .bg(color(self.hex))
            .border_1()
            .border_color(theme.swatch_inner_border())
            .flex_shrink_0();

        if self.selected && (reduced || sel_gen == 0) {
            swatch = swatch.shadow(vec![
                BoxShadow {
                    color: color(theme.bg_panel).into(),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(2.0),
                },
                BoxShadow {
                    color: color(theme.gray_900).into(),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(4.0),
                },
            ]);
        }

        swatch = apply_focus_ring(swatch, &focus, self.disabled, theme, px(2.0));

        if self.disabled {
            swatch = swatch.opacity(0.56).cursor_default();
        } else {
            swatch = swatch.cursor_pointer();
            if let Some(cb) = self.on_click {
                let cb_click = Rc::clone(&cb);
                let cb_key = cb;
                let focus_click = focus.clone();
                swatch = swatch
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

        if sel_gen > 0 && !reduced {
            let selected = self.selected;
            let anim_id = ElementId::NamedChild(
                Box::new(swatch_id),
                format!("sp-sw-ring-{sel_gen}").into(),
            );
            swatch
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(120)).with_easing(ease_out_quint()),
                    move |el, t| {
                        let p = if selected { t } else { 1.0 - t };
                        if p <= 0.02 {
                            el
                        } else {
                            let a = (p * 255.0).round().clamp(0.0, 255.0) as u8;
                            el.shadow(vec![
                                BoxShadow {
                                    color: hsla_alpha(theme.bg_panel, a),
                                    offset: point(px(0.0), px(0.0)),
                                    blur_radius: px(0.0),
                                    spread_radius: px(2.0 * p),
                                },
                                BoxShadow {
                                    color: hsla_alpha(theme.gray_900, a),
                                    offset: point(px(0.0), px(0.0)),
                                    blur_radius: px(0.0),
                                    spread_radius: px(4.0 * p),
                                },
                            ])
                        }
                    },
                )
                .into_any_element()
        } else {
            swatch.into_any_element()
        }
    }
}

/// Live lightbar color preview chip that cross-fades cleanly (`150ms`) on preset clicks
/// while staying 1:1 instant while dragging (`instant == true`).
#[derive(IntoElement)]
pub struct SpColorPreview {
    id: ElementId,
    hex: u32,
    size_px: f32,
    radius: Pixels,
    instant: bool,
}

impl SpColorPreview {
    pub fn new(id: impl Into<ElementId>, hex: u32) -> Self {
        Self {
            id: id.into(),
            hex,
            size_px: 24.0,
            radius: metrics::RADIUS_SM,
            instant: false,
        }
    }

    pub fn size_px(mut self, size_px: f32) -> Self {
        self.size_px = size_px;
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    pub fn instant(mut self, instant: bool) -> Self {
        self.instant = instant;
        self
    }
}

impl RenderOnce for SpColorPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let reduced = MotionPrefs::reduced(cx);
        let chip_id = self.id.clone();

        let state_key = ElementId::NamedChild(Box::new(chip_id.clone()), "sp-cp-st".into());
        let state = window.use_keyed_state(state_key, cx, |_, _| ColorPreviewState {
            last_hex: self.hex,
            from_hex: self.hex,
            anim_gen: 0,
            blend_active: false,
        });
        let (from_hex, anim_gen, blend_active) = state.update(cx, |s, _| {
            if self.instant {
                s.last_hex = self.hex;
                s.from_hex = self.hex;
                s.blend_active = false;
            } else if s.last_hex != self.hex {
                s.from_hex = s.last_hex;
                s.last_hex = self.hex;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
                s.blend_active = true;
            }
            (s.from_hex, s.anim_gen, s.blend_active)
        });

        let chip = div()
            .size(px(self.size_px))
            .rounded(self.radius)
            .border_1()
            .border_color(theme.swatch_inner_border())
            .flex_shrink_0();

        if !reduced && !self.instant && blend_active && anim_gen > 0 {
            let to_hex = self.hex;
            let anim_id = ElementId::NamedChild(
                Box::new(chip_id),
                format!("sp-cp-fade-{anim_gen}").into(),
            );
            chip.with_animation(
                anim_id,
                Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                move |el, t| el.bg(color(lerp_color(from_hex, to_hex, t))),
            )
            .into_any_element()
        } else {
            chip.bg(color(self.hex)).into_any_element()
        }
    }
}
