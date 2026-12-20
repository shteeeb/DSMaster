use gpui::{App, BoxShadow, Global, Hsla, Pixels, Rgba, WindowAppearance, point, px, rgb, rgba};

use crate::engine::profiles_store::ThemeMode;

pub const FONT_SANS: &str = "Source Sans 3";
pub const FONT_MONO: &str = "JetBrains Mono";

/// Shared Spectrum layout metrics (4px grid, compact desktop density).
pub mod metrics {
    use gpui::{Pixels, px};

    pub const CONTROL_H_SM: Pixels = px(28.0);
    pub const CONTROL_H_MD: Pixels = px(32.0);
    pub const LIST_ROW_H: Pixels = px(36.0);
    pub const RADIUS_XS: Pixels = px(4.0);
    pub const RADIUS_SM: Pixels = px(6.0);
    pub const RADIUS_MD: Pixels = px(8.0);
    pub const FOCUS_RING_W: Pixels = px(2.0);
}

/// Runtime UI theme combining an Adobe Spectrum-inspired neutral ramp with
/// DSMaster's bespoke Midnight Slate (Dark) and Daylight (Light) palettes.
///
/// Stored as a GPUI [`Global`] and read via [`Theme::of`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub is_dark: bool,
    pub mode: ThemeMode,

    // Spectrum-inspired neutral scale ramp
    pub gray_25: u32,
    pub gray_50: u32,
    pub gray_75: u32,
    pub gray_100: u32,
    pub gray_200: u32,
    pub gray_300: u32,
    pub gray_400: u32,
    pub gray_500: u32,
    pub gray_600: u32,
    pub gray_700: u32,
    pub gray_800: u32,
    pub gray_900: u32,

    // Bespoke Glacial Teal accent & focus ring
    pub accent_default: u32,
    pub accent_hover: u32,
    pub accent_down: u32,
    pub accent_subtle: Rgba,
    pub accent_fg: u32,
    pub focus_ring: u32,

    // Hardware & status semantics
    pub informative: u32,
    pub positive: u32,
    pub notice: u32,
    pub negative: u32,
    pub neutral_dot: u32,

    // Soft semantic alert/destructive surfaces
    pub warn_surface: u32,
    pub warn_border: u32,
    pub danger_surface: u32,
    pub danger_surface_hover: u32,
    pub danger_border: u32,
    pub close_hover: u32,

    // Semantic surface & border mappings
    pub bg_outer: u32,
    pub bg_canvas: u32,
    pub bg_panel: u32,
    pub bg_popover: u32,
    pub bg_control: u32,
    pub bg_control_hover: u32,
    pub bg_selected_subtle: Rgba,
    pub border_divider: u32,
    pub border_field: u32,
    pub border_field_hover: u32,

    // Text hierarchy
    pub text_heading: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_muted: u32,

    // DualSense illustration & calibration tones
    pub ds_shell_top: u32,
    pub ds_shell_mid: u32,
    pub ds_shell_bot: u32,
    pub ds_touchpad_top: u32,
    pub ds_touchpad_bot: u32,
    pub zone_secondary: u32,
    pub zone_blue: u32,
}

impl Global for Theme {}

impl Theme {
    /// Midnight Slate dark palette with Glacial Teal accent.
    pub fn dark() -> Self {
        Self::dark_with_mode(ThemeMode::Dark)
    }

    fn dark_with_mode(mode: ThemeMode) -> Self {
        let gray_25 = 0x0A0C10;
        let gray_50 = 0x101217;
        let gray_75 = 0x161920;
        let gray_100 = 0x1D212B;
        let gray_200 = 0x242936;
        let gray_300 = 0x282E3B;
        let gray_400 = 0x353C4C;
        let gray_500 = 0x4C5569;
        let gray_600 = 0x6E788F;
        let gray_700 = 0x9BA4B8;
        let gray_800 = 0xD8DEE9;
        let gray_900 = 0xF0F4F8;

        Self {
            is_dark: true,
            mode,
            gray_25,
            gray_50,
            gray_75,
            gray_100,
            gray_200,
            gray_300,
            gray_400,
            gray_500,
            gray_600,
            gray_700,
            gray_800,
            gray_900,

            accent_default: 0x38B2A6,
            accent_hover: 0x47C4B7,
            accent_down: 0x2B988D,
            accent_subtle: color_alpha(0x38B2A6, 0x24), // ~14%
            accent_fg: 0x091312,
            focus_ring: 0x52CFC2,

            informative: 0x38B2A6,
            positive: 0x43C59E,
            notice: 0xE2A44C,
            negative: 0xE06C75,
            neutral_dot: gray_600,

            warn_surface: 0x262016,
            warn_border: 0x4F3E22,
            danger_surface: 0x26191C,
            danger_surface_hover: 0x342025,
            danger_border: 0x542E34,
            close_hover: 0xC42B1C,

            bg_outer: 0x090A0E,
            bg_canvas: gray_50,
            bg_panel: gray_75,
            bg_popover: gray_75,
            bg_control: gray_100,
            bg_control_hover: gray_200,
            bg_selected_subtle: color_alpha(gray_800, 0x0F), // ~6%
            border_divider: gray_300,
            border_field: gray_500,
            border_field_hover: gray_600,

            text_heading: gray_900,
            text_primary: gray_800,
            text_secondary: gray_700,
            text_muted: gray_600,

            ds_shell_top: 0xD6DBE3,
            ds_shell_mid: 0xBBC2CD,
            ds_shell_bot: 0x9199A8,
            ds_touchpad_top: 0xCBD1DB,
            ds_touchpad_bot: 0xADB4C2,
            zone_secondary: 0x94A0B4,
            zone_blue: 0x3B82F6,
        }
    }

    /// Daylight light palette with deeper Glacial Teal accent.
    #[allow(dead_code)]
    pub fn light() -> Self {
        Self::light_with_mode(ThemeMode::Light)
    }

    fn light_with_mode(mode: ThemeMode) -> Self {
        let gray_25 = 0xFFFFFF;
        let gray_50 = 0xF0F2F6;
        let gray_75 = 0xFAFBFD;
        let gray_100 = 0xEEF1F6;
        let gray_200 = 0xE2E6EF;
        let gray_300 = 0xD3D9E4;
        let gray_400 = 0xBCC4D3;
        let gray_500 = 0x8A94A8;
        let gray_600 = 0x687387;
        let gray_700 = 0x4C5568;
        let gray_800 = 0x222733;
        let gray_900 = 0x10131A;

        Self {
            is_dark: false,
            mode,
            gray_25,
            gray_50,
            gray_75,
            gray_100,
            gray_200,
            gray_300,
            gray_400,
            gray_500,
            gray_600,
            gray_700,
            gray_800,
            gray_900,

            accent_default: 0x128C80,
            accent_hover: 0x0E766C,
            accent_down: 0x0A6058,
            accent_subtle: color_alpha(0x128C80, 0x1C), // ~11%
            accent_fg: 0xFFFFFF,
            focus_ring: 0x128C80,

            informative: 0x128C80,
            positive: 0x158F65,
            notice: 0xC97B16,
            negative: 0xCF444F,
            neutral_dot: gray_600,

            warn_surface: 0xFDF5E8,
            warn_border: 0xE7C58C,
            danger_surface: 0xFDEEEF,
            danger_surface_hover: 0xF9D9DC,
            danger_border: 0xE7A4AA,
            close_hover: 0xC42B1C,

            bg_outer: 0xDFE3EB,
            bg_canvas: gray_50,
            bg_panel: gray_75,
            bg_popover: gray_25,
            bg_control: gray_25,
            bg_control_hover: gray_200,
            bg_selected_subtle: color_alpha(gray_900, 0x0D), // ~5%
            border_divider: gray_300,
            border_field: gray_500,
            border_field_hover: gray_600,

            text_heading: gray_900,
            text_primary: gray_800,
            text_secondary: gray_700,
            text_muted: gray_600,

            ds_shell_top: 0xE8EBF0,
            ds_shell_mid: 0xD4D8E0,
            ds_shell_bot: 0xB4BAC4,
            ds_touchpad_top: 0xDFE3EA,
            ds_touchpad_bot: 0xC6CBD4,
            zone_secondary: 0x64748B,
            zone_blue: 0x2563EB,
        }
    }

    /// Resolves a [`ThemeMode`] against the platform [`WindowAppearance`].
    pub fn resolve(mode: ThemeMode, appearance: WindowAppearance) -> Self {
        let use_dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => matches!(
                appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        if use_dark {
            Self::dark_with_mode(mode)
        } else {
            Self::light_with_mode(mode)
        }
    }

    /// Reads the active [`Theme`] from GPUI's global state.
    #[inline]
    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_else(Self::dark)
    }

    /// Accent color in 0..=255 float RGB for the 3D DualSense software rasterizer.
    #[inline]
    pub fn accent_rgb_f32(&self) -> [f32; 3] {
        [
            ((self.accent_default >> 16) & 0xFF) as f32,
            ((self.accent_default >> 8) & 0xFF) as f32,
            (self.accent_default & 0xFF) as f32,
        ]
    }

    /// Elevation shadow for floating tooltips and picker popovers.
    pub fn overlay_shadow(&self) -> Vec<BoxShadow> {
        let alpha = if self.is_dark { 0x58 } else { 0x22 };
        vec![BoxShadow {
            color: hsla_alpha(0x000000, alpha),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(14.0),
            spread_radius: px(0.0),
        }]
    }

    /// Subtle lift shadow for the active pill inside `SpSegmentedControl`.
    pub fn segmented_active_shadow(&self) -> Vec<BoxShadow> {
        let alpha = if self.is_dark { 0x48 } else { 0x1A };
        vec![BoxShadow {
            color: hsla_alpha(0x000000, alpha),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
        }]
    }

    /// Subtle inner contrast outline for light/low-contrast color swatches.
    pub fn swatch_inner_border(&self) -> Rgba {
        if self.is_dark {
            color_alpha(0xFFFFFF, 0x38)
        } else {
            color_alpha(0x000000, 0x28)
        }
    }

    /// Outer focus ring shadow matching Spectrum's crisp 2px focus indicator.
    pub fn focus_ring_shadow(&self, offset: Pixels) -> Vec<BoxShadow> {
        let gap_color = color(self.bg_panel).into();
        let ring_color = color(self.focus_ring).into();
        vec![
            BoxShadow {
                color: gap_color,
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: offset,
            },
            BoxShadow {
                color: ring_color,
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: offset + metrics::FOCUS_RING_W,
            },
        ]
    }
}

#[inline]
pub fn color(hex: u32) -> Rgba {
    rgb(hex)
}

#[inline]
pub fn color_alpha(hex: u32, alpha: u8) -> Rgba {
    rgba((hex << 8) | alpha as u32)
}

#[inline]
pub fn hsla_alpha(hex: u32, alpha: u8) -> Hsla {
    color_alpha(hex, alpha).into()
}

#[inline]
pub fn rgb_to_u32(rgb: [u8; 3]) -> u32 {
    ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32)
}

pub fn rgb_to_hsv(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta < 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let s = if max < 1e-6 { 0.0 } else { delta / max };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(hex: u32) -> f64 {
        fn channel(byte: u32) -> f64 {
            let s = (byte as f64) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        let r = channel((hex >> 16) & 0xFF);
        let g = channel((hex >> 8) & 0xFF);
        let b = channel(hex & 0xFF);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contrast_ratio(a: u32, b: u32) -> f64 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn theme_resolve_respects_mode_and_os_appearance() {
        let d = Theme::resolve(ThemeMode::Dark, WindowAppearance::Light);
        assert!(d.is_dark);
        assert_eq!(d.mode, ThemeMode::Dark);

        let l = Theme::resolve(ThemeMode::Light, WindowAppearance::Dark);
        assert!(!l.is_dark);
        assert_eq!(l.mode, ThemeMode::Light);

        let sys_dark = Theme::resolve(ThemeMode::System, WindowAppearance::Dark);
        assert!(sys_dark.is_dark);
        assert_eq!(sys_dark.mode, ThemeMode::System);

        let sys_light = Theme::resolve(ThemeMode::System, WindowAppearance::Light);
        assert!(!sys_light.is_dark);
        assert_eq!(sys_light.mode, ThemeMode::System);
    }

    #[test]
    fn theme_presets_meet_text_and_accent_contrast_targets() {
        for theme in [Theme::dark(), Theme::light()] {
            let tag = if theme.is_dark { "dark" } else { "light" };
            for bg in [theme.bg_canvas, theme.bg_panel, theme.bg_control] {
                assert!(
                    contrast_ratio(theme.text_primary, bg) >= 7.0,
                    "{tag}: text_primary contrast too low on #{bg:06x}"
                );
                assert!(
                    contrast_ratio(theme.text_secondary, bg) >= 4.5,
                    "{tag}: text_secondary contrast too low on #{bg:06x}"
                );
            }
            // Bold accent button text (14px bold / UI control) must exceed WCAG AA UI/large >= 4.0:1
            assert!(
                contrast_ratio(theme.accent_fg, theme.accent_default) >= 4.0,
                "{tag}: accent_fg contrast too low on accent_default"
            );
        }
    }

    #[test]
    fn hsv_rgb_round_trip_for_primaries_and_presets() {
        let samples = [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [0, 102, 255],
            [242, 208, 107],
            [148, 86, 245],
            [0, 0, 0],
            [255, 255, 255],
        ];
        for rgb in samples {
            let (h, s, v) = rgb_to_hsv(rgb);
            let back = hsv_to_rgb(h, s, v);
            for i in 0..3 {
                assert!(
                    (rgb[i] as i32 - back[i] as i32).abs() <= 1,
                    "round-trip mismatch for {rgb:?}: got {back:?}"
                );
            }
        }
    }
}
