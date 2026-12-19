//! Body textures painted from the DualSense vector artwork with tiny-skia (once, lazily).
//!
//! Texels are RGBA8 where RGB is the albedo and A is a lightbar *emission mask* (0 = plain
//! surface, 255 = fully lit lightbar), so the lightbar colour can change every frame without
//! repainting the texture.

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

use super::mesh::{
    FACE_BUTTON_RADIUS, FACE_BUTTONS, STICK_CENTERS, TEX_H, TEX_ORIGIN, TEX_SCALE, TEX_W,
};
use crate::ui::dualsense_paths::{
    CHASSIS_CENTER, CREATE_BTN, DPAD_DOWN, DPAD_LEFT, DPAD_RIGHT, DPAD_UP, MUTE_BTN, OPTIONS_BTN,
    Seg, TOUCHPAD, WING_LEFT, WING_RIGHT,
};

pub struct Texture {
    pub w: u32,
    pub h: u32,
    pub texels: Vec<[u8; 4]>,
}

#[inline(always)]
fn clamp_tex_coord(x: f32, max_f: f32) -> f32 {
    if !(x > 0.0) {
        0.0
    } else if x > max_f {
        max_f
    } else {
        x
    }
}

impl Texture {
    /// Returns `true` if any texel has a non-zero lightbar emission mask in its alpha channel.
    pub fn has_emission(&self) -> bool {
        self.texels.iter().any(|p| p[3] != 0)
    }

    /// Bilinear lookup with edge clamping (`u`, `v` in texels; texel centres at `+0.5`).
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> [u8; 4] {
        let w = self.w as usize;
        let h = self.h as usize;
        debug_assert!(w > 0 && h > 0 && self.texels.len() >= w * h);
        let max_x = w - 1;
        let max_y = h - 1;
        // Clamp to [0, max] before truncating so non-negative cast equals floor and NaN → 0.
        let fx = clamp_tex_coord(u - 0.5, max_x as f32);
        let fy = clamp_tex_coord(v - 0.5, max_y as f32);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let x1 = (x0 + 1).min(max_x);
        let y1 = (y0 + 1).min(max_y);
        let tx = ((fx - x0 as f32) * 256.0) as u64;
        let ty = ((fy - y0 as f32) * 256.0) as u64;
        let row0 = y0 * w;
        let row1 = y1 * w;
        // SAFETY: x0, x1 <= w - 1 and y0, y1 <= h - 1, and texels.len() >= w * h.
        let (a, b, c, d) = unsafe {
            let ptr = self.texels.as_ptr();
            (
                *ptr.add(row0 + x0),
                *ptr.add(row0 + x1),
                *ptr.add(row1 + x0),
                *ptr.add(row1 + x1),
            )
        };
        let itx = 256 - tx;
        let ity = 256 - ty;
        let rb_top = ((a[0] as u64) | ((a[2] as u64) << 32)) * itx
            + ((b[0] as u64) | ((b[2] as u64) << 32)) * tx;
        let rb_bot = ((c[0] as u64) | ((c[2] as u64) << 32)) * itx
            + ((d[0] as u64) | ((d[2] as u64) << 32)) * tx;
        let rb = rb_top * ity + rb_bot * ty;

        let ga_top = ((a[1] as u64) | ((a[3] as u64) << 32)) * itx
            + ((b[1] as u64) | ((b[3] as u64) << 32)) * tx;
        let ga_bot = ((c[1] as u64) | ((c[3] as u64) << 32)) * itx
            + ((d[1] as u64) | ((d[3] as u64) << 32)) * tx;
        let ga = ga_top * ity + ga_bot * ty;

        [
            (rb >> 16) as u8,
            (ga >> 16) as u8,
            (rb >> 48) as u8,
            (ga >> 48) as u8,
        ]
    }

    /// Bilinear RGB lookup skipping the emission alpha channel (for textures with no emission
    /// or when the lightbar is off).
    #[inline]
    pub fn sample_rgb(&self, u: f32, v: f32) -> [u8; 3] {
        let w = self.w as usize;
        let h = self.h as usize;
        debug_assert!(w > 0 && h > 0 && self.texels.len() >= w * h);
        let max_x = w - 1;
        let max_y = h - 1;
        let fx = clamp_tex_coord(u - 0.5, max_x as f32);
        let fy = clamp_tex_coord(v - 0.5, max_y as f32);
        let x0 = fx as usize;
        let y0 = fy as usize;
        let x1 = (x0 + 1).min(max_x);
        let y1 = (y0 + 1).min(max_y);
        let tx = ((fx - x0 as f32) * 256.0) as u64;
        let ty = ((fy - y0 as f32) * 256.0) as u64;
        let row0 = y0 * w;
        let row1 = y1 * w;
        // SAFETY: x0, x1 <= w - 1 and y0, y1 <= h - 1, and texels.len() >= w * h.
        let (a, b, c, d) = unsafe {
            let ptr = self.texels.as_ptr();
            (
                *ptr.add(row0 + x0),
                *ptr.add(row0 + x1),
                *ptr.add(row1 + x0),
                *ptr.add(row1 + x1),
            )
        };
        let itx = 256 - tx;
        let ity = 256 - ty;
        let rb_top = ((a[0] as u64) | ((a[2] as u64) << 32)) * itx
            + ((b[0] as u64) | ((b[2] as u64) << 32)) * tx;
        let rb_bot = ((c[0] as u64) | ((c[2] as u64) << 32)) * itx
            + ((d[0] as u64) | ((d[2] as u64) << 32)) * tx;
        let rb = rb_top * ity + rb_bot * ty;

        let g_top = (a[1] as u32) * (itx as u32) + (b[1] as u32) * (tx as u32);
        let g_bot = (c[1] as u32) * (itx as u32) + (d[1] as u32) * (tx as u32);
        let g = (g_top * (ity as u32) + g_bot * (ty as u32)) >> 16;

        [(rb >> 16) as u8, g as u8, (rb >> 48) as u8]
    }
}

const PEARL: u32 = 0xECEFF4;
const PEARL_SEAM: u32 = 0x9CA5B4;
const OBSIDIAN: u32 = 0x1B1D22;
const UNDERSIDE: u32 = 0x2B2E35;
const TOUCHPAD_FILL: u32 = 0xE2E7EE;
const CAP_FILL: u32 = 0xD9DEE6;
const GLYPH: u32 = 0x6E7789;

fn rgb(hex: u32) -> Color {
    Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

fn paint(hex: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(rgb(hex));
    p.anti_alias = true;
    p
}

fn seg_path(segs: &[Seg]) -> Option<Path> {
    let mut b = PathBuilder::new();
    for &s in segs {
        match s {
            Seg::M(x, y) => b.move_to(x, y),
            Seg::L(x, y) => b.line_to(x, y),
            Seg::C(c1x, c1y, c2x, c2y, x, y) => b.cubic_to(c1x, c1y, c2x, c2y, x, y),
            Seg::Z => b.close(),
        }
    }
    b.finish()
}

fn circle(cx: f32, cy: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(cx, cy, r)
}

struct Canvas {
    pm: Pixmap,
    tf: Transform,
}

impl Canvas {
    fn new() -> Self {
        Self {
            pm: Pixmap::new(TEX_W, TEX_H).expect("texture size"),
            tf: Transform::from_translate(-TEX_ORIGIN[0], -TEX_ORIGIN[1])
                .post_scale(TEX_SCALE, TEX_SCALE),
        }
    }

    fn fill(&mut self, path: Option<Path>, hex: u32) {
        if let Some(p) = path {
            self.pm
                .fill_path(&p, &paint(hex), FillRule::Winding, self.tf, None);
        }
    }

    fn stroke(&mut self, path: Option<Path>, hex: u32, width: f32) {
        if let Some(p) = path {
            let st = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            self.pm.stroke_path(&p, &paint(hex), &st, self.tf, None);
        }
    }

    fn into_texels(self, emission: Option<&Pixmap>) -> Texture {
        let texels = self
            .pm
            .pixels()
            .iter()
            .enumerate()
            .map(|(i, px)| {
                let c = px.demultiply();
                let a = emission.map_or(0, |e| e.pixels()[i].alpha());
                [c.red(), c.green(), c.blue(), a]
            })
            .collect();
        Texture {
            w: TEX_W,
            h: TEX_H,
            texels,
        }
    }
}

fn lightbar_channels() -> Option<Path> {
    let mut p = PathBuilder::new();
    p.move_to(249.5, 166.0);
    p.line_to(275.0, 296.0);
    p.cubic_to(279.0, 314.0, 291.0, 324.0, 310.0, 326.5);
    p.move_to(656.5, 166.0);
    p.line_to(631.0, 296.0);
    p.cubic_to(627.0, 314.0, 615.0, 324.0, 596.0, 326.5);
    p.finish()
}

/// Top (face) texture: two-tone shell, touchpad, lightbar strips and button artwork.
pub fn paint_top() -> Texture {
    let mut c = Canvas::new();
    c.pm.fill(rgb(PEARL));
    // The chassis artwork stops just short of the outline; a wide stroke carries the obsidian
    // past the silhouette so the steep inner grip walls don't show a pearl sliver. The wings,
    // painted next, cover the part of the stroke that spills onto them.
    c.stroke(seg_path(CHASSIS_CENTER), OBSIDIAN, 14.0);
    c.fill(seg_path(CHASSIS_CENTER), OBSIDIAN);
    for wing in [WING_LEFT, WING_RIGHT] {
        c.fill(seg_path(wing), PEARL);
        c.stroke(seg_path(wing), PEARL_SEAM, 2.0);
    }

    // Lightbar channels (also written to the emission mask below).
    c.stroke(lightbar_channels(), 0x2A2E36, 9.0);

    c.fill(seg_path(TOUCHPAD), TOUCHPAD_FILL);
    c.stroke(seg_path(TOUCHPAD), 0xA3ACBB, 2.2);

    // Player LEDs (centre one lit) and the speaker grille.
    for i in 0..5 {
        let lit = i == 2;
        c.fill(
            circle(405.5 + i as f32 * 25.0, 337.0, if lit { 4.2 } else { 3.1 }),
            if lit { 0xF4F6FA } else { 0x3A414F },
        );
    }
    for i in 0..5 {
        c.fill(circle(415.5 + i as f32 * 20.0, 357.0, 3.2), 0x08090C);
    }
    for i in 0..4 {
        c.fill(circle(425.5 + i as f32 * 20.0, 371.0, 3.2), 0x08090C);
    }

    // Stick wells, PS button and mute bar on the obsidian chassis.
    for s in STICK_CENTERS {
        c.fill(circle(s[0], s[1], 60.0), 0x121418);
        c.stroke(circle(s[0], s[1], 60.0), 0x2C3038, 2.0);
    }
    c.fill(circle(455.5, 417.0, 17.0), 0x2B2F37);
    c.stroke(circle(455.5, 417.0, 17.0), 0x4A505C, 1.6);
    c.fill(seg_path(MUTE_BTN), 0x3A3F49);

    for segs in [CREATE_BTN, OPTIONS_BTN] {
        c.fill(seg_path(segs), 0xC9D0DA);
        c.stroke(seg_path(segs), 0x838E9F, 1.6);
    }
    for segs in [DPAD_UP, DPAD_DOWN, DPAD_LEFT, DPAD_RIGHT] {
        c.fill(seg_path(segs), CAP_FILL);
        c.stroke(seg_path(segs), 0x8F99AB, 1.6);
    }
    // D-pad arrows.
    let mut arrows = PathBuilder::new();
    for [a, b, cc] in [
        [(158.7, 244.0), (164.8, 253.8), (152.6, 253.8)],
        [(158.7, 347.0), (164.8, 337.2), (152.6, 337.2)],
        [(107.5, 295.5), (117.3, 289.4), (117.3, 301.6)],
        [(209.9, 295.5), (200.1, 289.4), (200.1, 301.6)],
    ] {
        arrows.move_to(a.0, a.1);
        arrows.line_to(b.0, b.1);
        arrows.line_to(cc.0, cc.1);
        arrows.close();
    }
    c.fill(arrows.finish(), GLYPH);

    // Face buttons: pearl caps with the four PlayStation glyphs.
    for (k, f) in FACE_BUTTONS.iter().enumerate() {
        let (cx, cy) = (f[0], f[1]);
        c.fill(circle(cx, cy, FACE_BUTTON_RADIUS + 1.0), CAP_FILL);
        c.stroke(circle(cx, cy, FACE_BUTTON_RADIUS), 0x8F99AB, 1.6);
        let mut g = PathBuilder::new();
        match k {
            0 => {
                g.move_to(cx, cy - 11.2);
                g.line_to(cx + 11.0, cy + 8.4);
                g.line_to(cx - 11.0, cy + 8.4);
                g.close();
            }
            1 => g.push_circle(cx, cy, 10.2),
            2 => {
                g.move_to(cx - 9.2, cy - 9.2);
                g.line_to(cx + 9.2, cy + 9.2);
                g.move_to(cx + 9.2, cy - 9.2);
                g.line_to(cx - 9.2, cy + 9.2);
            }
            _ => {
                g.push_rect(tiny_skia::Rect::from_xywh(cx - 8.8, cy - 8.8, 17.6, 17.6).unwrap());
            }
        }
        c.stroke(g.finish(), GLYPH, 3.6);
    }

    let mut emission = Pixmap::new(TEX_W, TEX_H).expect("texture size");
    if let Some(p) = lightbar_channels() {
        let st = Stroke {
            width: 7.0,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        emission.stroke_path(&p, &paint(0xFFFFFF), &st, c.tf, None);
    }
    c.into_texels(Some(&emission))
}

/// Underside texture: the obsidian back shell, with a faint seam ring around the grips.
pub fn paint_bottom() -> Texture {
    let mut c = Canvas::new();
    c.pm.fill(rgb(UNDERSIDE));
    for wing in [WING_LEFT, WING_RIGHT] {
        c.stroke(seg_path(wing), 0x2A2D34, 2.0);
    }
    c.into_texels(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::gyro_view::mesh::tex_uv;

    #[test]
    fn textures_carry_two_tone_shell_and_lightbar_mask() {
        let top = paint_top();
        assert_eq!(top.texels.len(), (TEX_W * TEX_H) as usize);
        let at = |ax: f32, ay: f32| {
            let uv = tex_uv(ax, ay);
            top.sample(uv[0], uv[1])
        };
        // Wing is pearl white, chassis between the sticks is obsidian.
        let wing = at(60.0, 450.0);
        let chassis = at(456.0, 470.0);
        assert!(wing[0] > 200 && wing[3] == 0, "{wing:?}");
        assert!(chassis[0] < 60, "{chassis:?}");
        // The lightbar strip next to the touchpad is emissive.
        assert!(at(262.0, 230.0)[3] > 200);
        assert!(at(456.0, 240.0)[3] == 0, "touchpad is not emissive");
    }
}
