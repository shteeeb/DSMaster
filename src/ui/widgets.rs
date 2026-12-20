//! Domain-specific controller visualizers, tooltips, and diagnostic tiles.
//!
//! General UI primitives now live in `src/ui/spectrum/`.

use gpui::{
    AnyView, App, Context, Div, FontWeight, IntoElement, PathBuilder, Render, SharedString,
    Window, canvas, div, point, prelude::*, px, relative,
};

use super::theme::{FONT_MONO, FONT_SANS, Theme, color, color_alpha};
use crate::engine::profile::{DeadzoneShape, StickTuning};
use crate::i18n::{t_args_str, t_str};

pub const SLIDER_SLOTS: usize = 28;

pub fn meter_row(
    label: impl Into<SharedString>,
    value: u8,
    bar_color: u32,
    theme: &Theme,
) -> Div {
    meter_row_with_width(label, 88.0, value, bar_color, theme)
}

pub fn meter_row_with_width(
    label: impl Into<SharedString>,
    label_w: f32,
    value: u8,
    bar_color: u32,
    theme: &Theme,
) -> Div {
    let pct = value as f32 / 255.0;
    div()
        .w_full()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .min_w(px(label_w))
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(13.0))
                .text_color(color(theme.text_secondary))
                .child(label.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h(px(8.0))
                .rounded_full()
                .bg(color(theme.gray_100))
                .border_1()
                .border_color(color(theme.border_divider))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(pct))
                        .rounded_full()
                        .bg(color(bar_color)),
                ),
        )
        .child(
            div()
                .w(px(36.0))
                .flex_shrink_0()
                .text_right()
                .font_family(FONT_MONO)
                .text_size(px(12.5))
                .text_color(color(theme.text_primary))
                .child(format!("{value}")),
        )
}

fn stick_point_in_circle(x: u8, y: u8, field_px: f32, dot_px: f32) -> (f32, f32) {
    let nx = (x as f32 - 128.0) / 127.5;
    let ny = (y as f32 - 128.0) / 127.5;
    let mag = (nx * nx + ny * ny).sqrt();
    let (cx, cy) = if mag > 1.0 {
        (nx / mag, ny / mag)
    } else {
        (nx, ny)
    };
    let r = (field_px - dot_px) * 0.5 - 3.0;
    let left = field_px * 0.5 + cx * r - dot_px * 0.5;
    let top = field_px * 0.5 + cy * r - dot_px * 0.5;
    (left, top)
}

/// Circular deadzone & anti-deadzone visualizer
pub fn deadzone_showcase(
    raw: [u8; 2],
    out: [u8; 2],
    tuning: StickTuning,
    connected: bool,
    theme: &Theme,
) -> Div {
    const FIELD_PX: f32 = 128.0;
    const DOT_PX: f32 = 10.0;

    let (raw_left, raw_top) = stick_point_in_circle(raw[0], raw[1], FIELD_PX, DOT_PX);
    let (out_left, out_top) = stick_point_in_circle(out[0], out[1], FIELD_PX, DOT_PX);

    let mut field = div()
        .relative()
        .size(px(FIELD_PX))
        .rounded_full()
        .bg(color(theme.gray_100))
        .border_1()
        .border_color(color(theme.border_field))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left(px(FIELD_PX * 0.25))
                .top(px(FIELD_PX * 0.25))
                .size(px(FIELD_PX * 0.5))
                .rounded_full()
                .border_1()
                .border_color(color_alpha(theme.border_field, 0x66)),
        )
        .child(
            div()
                .absolute()
                .left(px(FIELD_PX * 0.5))
                .top(px(8.0))
                .w(px(1.0))
                .h(px(FIELD_PX - 16.0))
                .bg(color_alpha(theme.border_field, 0x80)),
        )
        .child(
            div()
                .absolute()
                .top(px(FIELD_PX * 0.5))
                .left(px(8.0))
                .h(px(1.0))
                .w(px(FIELD_PX - 16.0))
                .bg(color_alpha(theme.border_field, 0x80)),
        );

    if tuning.shape != DeadzoneShape::Passthrough && tuning.outer_deadzone > 0.005 {
        let sat_frac = (1.0 - tuning.outer_deadzone.clamp(0.0, 0.40)).clamp(0.4, 1.0);
        let d_outer = FIELD_PX * sat_frac;
        let offset = (FIELD_PX - d_outer) * 0.5;
        field = field.child(
            div()
                .absolute()
                .left(px(offset))
                .top(px(offset))
                .size(px(d_outer))
                .rounded_full()
                .border_1()
                .border_color(color_alpha(theme.positive, 0x70)),
        );
    }

    if tuning.shape != DeadzoneShape::Passthrough && tuning.anti_deadzone > 0.001 {
        let d_anti = (FIELD_PX * tuning.anti_deadzone.clamp(0.0, 0.45)).max(6.0);
        let offset = (FIELD_PX - d_anti) * 0.5;
        field = field.child(
            div()
                .absolute()
                .left(px(offset))
                .top(px(offset))
                .size(px(d_anti))
                .rounded_full()
                .border_1()
                .border_color(color(theme.zone_secondary))
                .bg(color_alpha(theme.zone_secondary, 0x24)),
        );
    }

    if tuning.shape == DeadzoneShape::Axial && tuning.deadzone > 0.001 {
        let band = (FIELD_PX * tuning.deadzone.clamp(0.0, 0.49)).max(6.0);
        let offset = (FIELD_PX - band) * 0.5;
        field = field
            .child(
                div()
                    .absolute()
                    .left(px(offset))
                    .top(px(0.0))
                    .w(px(band))
                    .h(px(FIELD_PX))
                    .border_x_1()
                    .border_color(color_alpha(theme.accent_default, 0x80))
                    .bg(color_alpha(theme.accent_default, 0x18)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(offset))
                    .w(px(FIELD_PX))
                    .h(px(band))
                    .border_y_1()
                    .border_color(color_alpha(theme.accent_default, 0x80))
                    .bg(color_alpha(theme.accent_default, 0x18)),
            );
    } else if tuning.shape == DeadzoneShape::Radial && tuning.deadzone > 0.001 {
        let d_dz = (FIELD_PX * tuning.deadzone.clamp(0.0, 0.49)).max(6.0);
        let offset = (FIELD_PX - d_dz) * 0.5;
        field = field.child(
            div()
                .absolute()
                .left(px(offset))
                .top(px(offset))
                .size(px(d_dz))
                .rounded_full()
                .border_1()
                .border_color(color(theme.accent_default))
                .bg(color_alpha(theme.accent_default, 0x1E)),
        );
    }

    field = field
        .child(
            div()
                .absolute()
                .left(px(raw_left))
                .top(px(raw_top))
                .size(px(DOT_PX))
                .rounded_full()
                .border_2()
                .border_color(color(theme.text_secondary))
                .bg(color(theme.gray_100)),
        )
        .child(
            div()
                .absolute()
                .left(px(out_left))
                .top(px(out_top))
                .size(px(DOT_PX))
                .rounded_full()
                .bg(color(theme.accent_default))
                .border_1()
                .border_color(color(theme.gray_100)),
        );

    let raw_pct = ((((raw[0] as f32 - 128.0) / 127.5).hypot((raw[1] as f32 - 128.0) / 127.5))
        .min(1.0)
        * 100.0)
        .round() as u32;
    let out_pct = ((((out[0] as f32 - 128.0) / 127.5).hypot((out[1] as f32 - 128.0) / 127.5))
        .min(1.0)
        * 100.0)
        .round() as u32;

    let readout = if connected {
        t_args_str(
            "sticks-live-readout",
            &[("raw", raw_pct.into()), ("output", out_pct.into())],
        )
    } else {
        t_str("sticks-live-test")
    };

    let readout_el = div()
        .text_xs()
        .font_family(FONT_MONO)
        .whitespace_nowrap()
        .text_color(color(theme.text_secondary))
        .child(readout);

    div()
        .w(px(144.0))
        .flex()
        .flex_col()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .child(field)
        .child(readout_el)
}

/// Single-accent vector Response Curve plot
pub fn response_curve_chart(raw: [u8; 2], tuning: StickTuning, theme: &Theme) -> Div {
    let t = *theme;
    let raw_mag = (((raw[0] as f32 - 128.0) / 127.5).hypot((raw[1] as f32 - 128.0) / 127.5))
        .clamp(0.0, 1.0);

    let eval_output = move |x: f32| -> f32 {
        if tuning.shape == DeadzoneShape::Passthrough {
            return x.clamp(0.0, 1.0);
        }
        let dz = tuning.deadzone.clamp(0.0, 0.49);
        if x <= dz {
            return 0.0;
        }
        let outer = tuning.outer_deadzone.clamp(0.0, 0.40);
        let span = (1.0 - dz - outer).max(0.05);
        let norm = ((x - dz) / span).clamp(0.0, 1.0);
        let curved = tuning.curve.apply(norm);
        let adz = tuning.anti_deadzone.clamp(0.0, 0.45);
        (adz + curved * (1.0 - adz)).clamp(0.0, 1.0)
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .flex_shrink_0()
        .child(
            div()
                .size(px(128.0))
                .rounded(px(8.0))
                .bg(color(t.gray_100))
                .border_1()
                .border_color(color(t.border_field))
                .overflow_hidden()
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let pad = 12.0;
                            let ox = f32::from(bounds.origin.x) + pad;
                            let oy = f32::from(bounds.origin.y) + pad;
                            let w = (f32::from(bounds.size.width) - pad * 2.0).max(10.0);
                            let h = (f32::from(bounds.size.height) - pad * 2.0).max(10.0);
                            let pt = |u: f32, v: f32| point(px(ox + u * w), px(oy + (1.0 - v) * h));

                            // Subtle 4x4 grid
                            let mut grid = PathBuilder::stroke(px(1.0));
                            for i in 0..=4 {
                                let u = i as f32 / 4.0;
                                grid.move_to(pt(u, 0.0));
                                grid.line_to(pt(u, 1.0));
                                grid.move_to(pt(0.0, u));
                                grid.line_to(pt(1.0, u));
                            }
                            if let Ok(p) = grid.build() {
                                window.paint_path(p, color_alpha(t.border_field, 0x55));
                            }

                            // Linear reference diagonal
                            let mut diag = PathBuilder::stroke(px(1.0));
                            diag.move_to(pt(0.0, 0.0));
                            diag.line_to(pt(1.0, 1.0));
                            if let Ok(p) = diag.build() {
                                window.paint_path(p, color_alpha(t.text_muted, 0x55));
                            }

                            // Deadzone shaded band on X-axis
                            let dz = tuning.deadzone.clamp(0.0, 0.9);
                            if dz > 0.005 {
                                let mut band = PathBuilder::fill();
                                band.move_to(pt(0.0, 0.0));
                                band.line_to(pt(dz, 0.0));
                                band.line_to(pt(dz, 1.0));
                                band.line_to(pt(0.0, 1.0));
                                band.close();
                                if let Ok(p) = band.build() {
                                    window.paint_path(p, color_alpha(t.text_muted, 0x1A));
                                }
                            }

                            // Single-accent subtle curve area fill
                            let steps = 40usize;
                            let mut area = PathBuilder::fill();
                            area.move_to(pt(0.0, 0.0));
                            for i in 0..=steps {
                                let u = i as f32 / steps as f32;
                                area.line_to(pt(u, eval_output(u)));
                            }
                            area.line_to(pt(1.0, 0.0));
                            area.close();
                            if let Ok(p) = area.build() {
                                window.paint_path(p, color_alpha(t.accent_default, 0x18));
                            }

                            // Main transfer curve stroke
                            let mut curve = PathBuilder::stroke(px(2.0));
                            for i in 0..=steps {
                                let u = i as f32 / steps as f32;
                                let p = pt(u, eval_output(u));
                                if i == 0 {
                                    curve.move_to(p);
                                } else {
                                    curve.line_to(p);
                                }
                            }
                            if let Ok(p) = curve.build() {
                                window.paint_path(p, color(t.accent_default));
                            }

                            // Neutral crosshair guides + crisp solid position marker (zero halo)
                            let ly = eval_output(raw_mag);
                            let cx = ox + raw_mag * w;
                            let cy = oy + (1.0 - ly) * h;

                            let mut guides = PathBuilder::stroke(px(1.0));
                            guides.move_to(point(px(cx), px(oy + h)));
                            guides.line_to(point(px(cx), px(cy)));
                            guides.line_to(point(px(ox), px(cy)));
                            if let Ok(p) = guides.build() {
                                window.paint_path(p, color_alpha(t.text_secondary, 0x65));
                            }

                            let add_dot = |b: &mut PathBuilder, r: f32| {
                                let k = 0.552_284_7 * r;
                                b.move_to(point(px(cx), px(cy - r)));
                                b.cubic_bezier_to(
                                    point(px(cx + r), px(cy)),
                                    point(px(cx + k), px(cy - r)),
                                    point(px(cx + r), px(cy - k)),
                                );
                                b.cubic_bezier_to(
                                    point(px(cx), px(cy + r)),
                                    point(px(cx + r), px(cy + k)),
                                    point(px(cx + k), px(cy + r)),
                                );
                                b.cubic_bezier_to(
                                    point(px(cx - r), px(cy)),
                                    point(px(cx - k), px(cy + r)),
                                    point(px(cx - r), px(cy + k)),
                                );
                                b.cubic_bezier_to(
                                    point(px(cx), px(cy - r)),
                                    point(px(cx - r), px(cy - k)),
                                    point(px(cx - k), px(cy - r)),
                                );
                                b.close();
                            };
                            let mut rim = PathBuilder::fill();
                            add_dot(&mut rim, 5.0);
                            if let Ok(p) = rim.build() {
                                window.paint_path(p, color(t.gray_100));
                            }
                            let mut core = PathBuilder::fill();
                            add_dot(&mut core, 3.6);
                            if let Ok(p) = core.build() {
                                window.paint_path(p, color(t.text_heading));
                            }
                        },
                    )
                    .size_full(),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w(px(128.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(color(t.text_muted))
                        .child(crate::i18n::t("sticks-curve-in-out")),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color(t.text_secondary))
                        .child(tuning.curve.label()),
                ),
        )
}

/// Flat trigger travel gauge column
pub fn trigger_travel_gauge(
    label: impl Into<SharedString>,
    analog: u8,
    deadzone: u8,
    hair_trigger: u8,
    preset_label: impl Into<SharedString>,
    override_active: bool,
    theme: &Theme,
) -> Div {
    let pull_ratio = (analog as f32 / 255.0).clamp(0.0, 1.0);
    let dz_ratio = (deadzone as f32 / 255.0).clamp(0.0, 0.5);
    let hair_ratio = (hair_trigger as f32 / 255.0).clamp(0.15, 1.0);
    let pct = ((analog as f32 / 255.0) * 100.0).round() as u32;

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color(theme.text_primary))
                                .child(label.into()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(color(if override_active {
                                    theme.accent_default
                                } else {
                                    theme.text_muted
                                }))
                                .child(preset_label.into()),
                        ),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.5))
                        .text_color(color(if analog > 4 {
                            theme.accent_default
                        } else {
                            theme.text_secondary
                        }))
                        .child(format!("{pct}% · {analog}")),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(12.0))
                .rounded(px(6.0))
                .bg(color(theme.gray_100))
                .border_1()
                .border_color(color(theme.border_field))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(relative(dz_ratio))
                        .bg(color_alpha(theme.negative, 0x3A)),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(relative(pull_ratio))
                        .bg(color(theme.accent_default)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(hair_ratio))
                        .ml(px(-1.0))
                        .w(px(2.0))
                        .bg(color(theme.text_heading)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(color(theme.text_muted))
                .child(format!(
                    "Deadzone {}%",
                    (deadzone as f32 * 100.0 / 255.0).round() as u32
                ))
                .child(format!(
                    "Hair cap {}%",
                    (hair_trigger as f32 * 100.0 / 255.0).round() as u32
                )),
        )
}

struct TextTooltip {
    text: SharedString,
}

impl Render for TextTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div().pl_2().pt_2().child(
            div()
                .px_3()
                .py_2()
                .rounded(px(8.0))
                .bg(color(theme.bg_popover))
                .border_1()
                .border_color(color(theme.border_field))
                .shadow(theme.overlay_shadow())
                .text_size(px(13.0))
                .font_family(FONT_SANS)
                .text_color(color(theme.text_primary))
                .whitespace_nowrap()
                .child(self.text.clone()),
        )
    }
}

pub fn text_tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_window, cx| {
        let text = text.clone();
        cx.new(|_| TextTooltip { text }).into()
    }
}

/// Compact key-value tile for the Device Info diagnostics grid
pub fn info_kv_tile(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    theme: &Theme,
) -> Div {
    let val_el = div()
        .text_size(px(13.0))
        .font_family(FONT_MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.gray_900))
        .whitespace_nowrap()
        .child(value.into());
    div()
        .flex_1()
        .min_w(px(180.0))
        .px_3()
        .py_2()
        .rounded(px(6.0))
        .bg(color(theme.bg_control))
        .border_1()
        .border_color(color(theme.border_divider))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(color(theme.text_muted))
                .child(label.into()),
        )
        .child(val_el)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_point_in_circle_centers_and_clamps_diagonals() {
        let field = 128.0;
        let dot = 10.0;
        let (cx, cy) = stick_point_in_circle(128, 128, field, dot);
        let expected_center = (field - dot) * 0.5;
        assert!((cx - expected_center).abs() < 0.01);
        assert!((cy - expected_center).abs() < 0.01);

        let (dx, dy) = stick_point_in_circle(255, 255, field, dot);
        assert!(dx >= 0.0 && dx <= field - dot);
        assert!(dy >= 0.0 && dy <= field - dot);
        let dist_from_center =
            ((dx + dot * 0.5) - field * 0.5).hypot((dy + dot * 0.5) - field * 0.5);
        assert!(dist_from_center <= field * 0.5 - 3.0 + 0.01);
    }
}
