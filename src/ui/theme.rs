use gpui::{App, BoxShadow, Global, Hsla, Pixels, Rgba, WindowAppearance, point, px, rgb, rgba};

use crate::engine::profiles_store::{ThemeAccent, ThemeMode, ThemePalette};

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
    pub palette: ThemePalette,
    pub accent: ThemeAccent,
    /// `true` when `accent == ThemeAccent::MatchLightbar` and a valid lightbar color was applied.
    pub accent_from_lightbar: bool,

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

#[derive(Clone, Copy)]
struct SurfaceRamp {
    gray_25: u32,
    gray_50: u32,
    gray_75: u32,
    gray_100: u32,
    gray_200: u32,
    gray_300: u32,
    gray_400: u32,
    gray_500: u32,
    gray_600: u32,
    gray_700: u32,
    gray_800: u32,
    gray_900: u32,
    bg_outer: u32,
    positive: u32,
    notice: u32,
    negative: u32,
    warn_surface: u32,
    warn_border: u32,
    danger_surface: u32,
    danger_surface_hover: u32,
    danger_border: u32,
}

#[derive(Clone, Copy)]
struct AccentTokens {
    default: u32,
    hover: u32,
    down: u32,
    subtle: Rgba,
    fg: u32,
    focus_ring: u32,
}

impl SurfaceRamp {
    fn for_palette(palette: ThemePalette, is_dark: bool) -> Self {
        match (palette, is_dark) {
            (ThemePalette::MidnightSlate, true) => Self {
                gray_25: 0x0A0C10,
                gray_50: 0x101217,
                gray_75: 0x161920,
                gray_100: 0x1D212B,
                gray_200: 0x242936,
                gray_300: 0x282E3B,
                gray_400: 0x353C4C,
                gray_500: 0x4C5569,
                gray_600: 0x6E788F,
                gray_700: 0x9BA4B8,
                gray_800: 0xD8DEE9,
                gray_900: 0xF0F4F8,
                bg_outer: 0x090A0E,
                positive: 0x43C59E,
                notice: 0xE2A44C,
                negative: 0xE06C75,
                warn_surface: 0x262016,
                warn_border: 0x4F3E22,
                danger_surface: 0x26191C,
                danger_surface_hover: 0x342025,
                danger_border: 0x542E34,
            },
            (ThemePalette::MidnightSlate, false) => Self {
                gray_25: 0xFFFFFF,
                gray_50: 0xF0F2F6,
                gray_75: 0xFAFBFD,
                gray_100: 0xEEF1F6,
                gray_200: 0xE2E6EF,
                gray_300: 0xD3D9E4,
                gray_400: 0xBCC4D3,
                gray_500: 0x8A94A8,
                gray_600: 0x687387,
                gray_700: 0x4C5568,
                gray_800: 0x222733,
                gray_900: 0x10131A,
                bg_outer: 0xDFE3EB,
                positive: 0x158F65,
                notice: 0xC97B16,
                negative: 0xCF444F,
                warn_surface: 0xFDF5E8,
                warn_border: 0xE7C58C,
                danger_surface: 0xFDEEEF,
                danger_surface_hover: 0xF9D9DC,
                danger_border: 0xE7A4AA,
            },
            (ThemePalette::Graphite, true) => Self {
                gray_25: 0x0F0F10,
                gray_50: 0x141416,
                gray_75: 0x1B1B1E,
                gray_100: 0x232327,
                gray_200: 0x2C2C31,
                gray_300: 0x333339,
                gray_400: 0x43434B,
                gray_500: 0x5A5A63,
                gray_600: 0x7C7C85,
                gray_700: 0xA6A6AE,
                gray_800: 0xDCDCE0,
                gray_900: 0xF4F4F6,
                bg_outer: 0x0B0B0C,
                positive: 0x43C59E,
                notice: 0xE2A44C,
                negative: 0xE06C75,
                warn_surface: 0x262016,
                warn_border: 0x4F3E22,
                danger_surface: 0x26191C,
                danger_surface_hover: 0x342025,
                danger_border: 0x542E34,
            },
            (ThemePalette::Graphite, false) => Self {
                gray_25: 0xFFFFFF,
                gray_50: 0xF3F3F4,
                gray_75: 0xFAFAFB,
                gray_100: 0xEFEFF1,
                gray_200: 0xE5E5E8,
                gray_300: 0xD7D7DC,
                gray_400: 0xC1C1C8,
                gray_500: 0x91919A,
                gray_600: 0x6E6E77,
                gray_700: 0x52525A,
                gray_800: 0x242428,
                gray_900: 0x111114,
                bg_outer: 0xE2E2E4,
                positive: 0x158F65,
                notice: 0xC97B16,
                negative: 0xCF444F,
                warn_surface: 0xFDF5E8,
                warn_border: 0xE7C58C,
                danger_surface: 0xFDEEEF,
                danger_surface_hover: 0xF9D9DC,
                danger_border: 0xE7A4AA,
            },
            (ThemePalette::Catppuccin, true) => Self {
                // Catppuccin Mocha mapped onto Spectrum elevation steps
                gray_25: 0x181825,  // Mantle
                gray_50: 0x1E1E2E,  // Base
                gray_75: 0x242436,  // Elevated card
                gray_100: 0x313244, // Surface0
                gray_200: 0x3B3D52, // Surface0/1 hover
                gray_300: 0x45475A, // Surface1
                gray_400: 0x585B70, // Surface2
                gray_500: 0x6C7086, // Overlay0
                gray_600: 0x7F849C, // Overlay1
                gray_700: 0xA6ADC8, // Subtext0
                gray_800: 0xCDD6F4, // Text
                gray_900: 0xE4E9FB, // Crisp heading
                bg_outer: 0x11111B, // Crust
                positive: 0xA6E3A1, // Mocha Green
                notice: 0xF9E2AF,   // Mocha Yellow
                negative: 0xF38BA8, // Mocha Red
                warn_surface: 0x2E2A22,
                warn_border: 0x5E5138,
                danger_surface: 0x301E28,
                danger_surface_hover: 0x3F2633,
                danger_border: 0x663A4B,
            },
            (ThemePalette::Catppuccin, false) => Self {
                // Catppuccin Latte mapped onto Spectrum elevation steps
                gray_25: 0xFFFFFF,
                gray_50: 0xEFF1F5,  // Base
                gray_75: 0xF7F8FB,  // Elevated card
                gray_100: 0xE6E9EF, // Mantle
                gray_200: 0xDCE0E8, // Crust
                gray_300: 0xCCD0DA, // Surface0
                gray_400: 0xBCC0CC, // Surface1
                gray_500: 0x9CA0B0, // Overlay0
                gray_600: 0x7C7F93, // Overlay2
                gray_700: 0x565972, // Subtext1
                gray_800: 0x3B3E54, // Deep Latte ink
                gray_900: 0x232638, // Crisp heading
                bg_outer: 0xDCE0E8,
                positive: 0x2E8A44, // Latte Green (contrast-tuned)
                notice: 0xBF6B0D,   // Latte Peach/Yellow
                negative: 0xD20F39, // Latte Red
                warn_surface: 0xFDF3E4,
                warn_border: 0xE8C089,
                danger_surface: 0xFCEBF0,
                danger_surface_hover: 0xF8D5DF,
                danger_border: 0xE69DB0,
            },
            (ThemePalette::Obsidian, true) => Self {
                // Near-black OLED
                gray_25: 0x050506,
                gray_50: 0x09090B,
                gray_75: 0x111114,
                gray_100: 0x18181C,
                gray_200: 0x222228,
                gray_300: 0x292930,
                gray_400: 0x393942,
                gray_500: 0x52525E,
                gray_600: 0x767684,
                gray_700: 0xA4A4B0,
                gray_800: 0xE2E2E8,
                gray_900: 0xFAFAFC,
                bg_outer: 0x000000,
                positive: 0x34C78A,
                notice: 0xE5A946,
                negative: 0xEB6B78,
                warn_surface: 0x221C12,
                warn_border: 0x4A3A1E,
                danger_surface: 0x241519,
                danger_surface_hover: 0x331D23,
                danger_border: 0x522B33,
            },
            (ThemePalette::Obsidian, false) => Self {
                // Paper High-Contrast Light
                gray_25: 0xFFFFFF,
                gray_50: 0xF7F7F9,
                gray_75: 0xFFFFFF,
                gray_100: 0xEFEFF3,
                gray_200: 0xE3E3E9,
                gray_300: 0xD1D1DA,
                gray_400: 0xB8B8C4,
                gray_500: 0x868694,
                gray_600: 0x60606D,
                gray_700: 0x40404B,
                gray_800: 0x18181E,
                gray_900: 0x09090D,
                bg_outer: 0xE4E4EA,
                positive: 0x0F8A5A,
                notice: 0xBC6C0A,
                negative: 0xC93645,
                warn_surface: 0xFEF6E8,
                warn_border: 0xE4BE82,
                danger_surface: 0xFEECEF,
                danger_surface_hover: 0xFAD7DD,
                danger_border: 0xE39AA4,
            },
        }
    }
}

impl AccentTokens {
    fn curated(accent: ThemeAccent, is_dark: bool) -> Self {
        let subtle_alpha = if is_dark { 0x24 } else { 0x1C };
        let (default, hover, down, fg, focus_ring) = match (accent, is_dark) {
            (ThemeAccent::Cobalt, true) => (0x4C8DFF, 0x6AA1FF, 0x3A7AEA, 0x08101C, 0x75A8FF),
            (ThemeAccent::Cobalt, false) => (0x2563EB, 0x1D4ED8, 0x1E40AF, 0xFFFFFF, 0x2563EB),
            (ThemeAccent::Mauve, true) => (0xCBA6F7, 0xD7B8FA, 0xB88CEB, 0x110B1A, 0xDEC3FC),
            (ThemeAccent::Mauve, false) => (0x8839EF, 0x7528DC, 0x621CC2, 0xFFFFFF, 0x8839EF),
            (ThemeAccent::Amber, true) => (0xE8A838, 0xF2B94F, 0xD49426, 0x140E05, 0xF7C666),
            (ThemeAccent::Amber, false) => (0xB26408, 0x9A5506, 0x814605, 0xFFFFFF, 0xB26408),
            (ThemeAccent::Coral, true) => (0xF06A7B, 0xF78090, 0xDB5567, 0x16090B, 0xFA94A2),
            (ThemeAccent::Coral, false) => (0xCC334E, 0xB52841, 0x9C1F36, 0xFFFFFF, 0xCC334E),
            (ThemeAccent::Emerald, true) => (0x34C78A, 0x4AD49B, 0x25B076, 0x07140E, 0x5EDEA8),
            (ThemeAccent::Emerald, false) => (0x0F8A5A, 0x0C754C, 0x09603E, 0xFFFFFF, 0x0F8A5A),
            // Glacial Teal (default fallback)
            (_, true) => (0x38B2A6, 0x47C4B7, 0x2B988D, 0x091312, 0x52CFC2),
            (_, false) => (0x128C80, 0x0E766C, 0x0A6058, 0xFFFFFF, 0x128C80),
        };
        Self {
            default,
            hover,
            down,
            subtle: color_alpha(default, subtle_alpha),
            fg,
            focus_ring,
        }
    }

    /// Derives contrast-safe accent tokens from a DualSense lightbar RGB color.
    /// Returns `None` when the lightbar color is near-black (LEDs off).
    fn from_lightbar(rgb: [u8; 3], is_dark: bool) -> Option<Self> {
        let max_ch = rgb[0].max(rgb[1]).max(rgb[2]);
        if max_ch < 28 {
            return None;
        }

        let (h, s, _l) = rgb_to_hsl(rgb);
        let fg = if is_dark { 0x090D12 } else { 0xFFFFFF };
        let subtle_alpha = if is_dark { 0x24 } else { 0x1C };

        // Neutral/white lightbar stays clean silver/slate instead of inventing an arbitrary hue.
        if s < 0.08 {
            let (default, hover, down, focus_ring) = if is_dark {
                (0xB8C2D1, 0xCBD4E1, 0x9FAAC0, 0xD4DCE8)
            } else {
                (0x475266, 0x394254, 0x2C3444, 0x475266)
            };
            return Some(Self {
                default,
                hover,
                down,
                subtle: color_alpha(default, subtle_alpha),
                fg,
                focus_ring,
            });
        }

        let sat = s.clamp(0.46, 0.84);
        let mut lit = if is_dark { 0.60 } else { 0.40 };

        // Nudge lightness so `fg` on `default` always clears >= 4.5:1 WCAG AA contrast.
        for _ in 0..16 {
            let candidate = rgb_to_u32(hsl_to_rgb(h, sat, lit));
            if contrast_ratio_hex(fg, candidate) >= 4.6 {
                break;
            }
            if is_dark {
                lit = (lit + 0.025).min(0.84);
            } else {
                lit = (lit - 0.025).max(0.20);
            }
        }

        let default = rgb_to_u32(hsl_to_rgb(h, sat, lit));
        let hover = rgb_to_u32(hsl_to_rgb(
            h,
            sat,
            if is_dark {
                (lit + 0.06).min(0.88)
            } else {
                (lit - 0.06).max(0.16)
            },
        ));
        let down = rgb_to_u32(hsl_to_rgb(
            h,
            sat,
            if is_dark {
                (lit - 0.07).max(0.32)
            } else {
                (lit - 0.12).max(0.12)
            },
        ));
        let focus_ring = if is_dark {
            rgb_to_u32(hsl_to_rgb(h, sat, (lit + 0.10).min(0.90)))
        } else {
            default
        };

        Some(Self {
            default,
            hover,
            down,
            subtle: color_alpha(default, subtle_alpha),
            fg,
            focus_ring,
        })
    }
}

impl Theme {
    /// Graphite dark palette (default) with Cobalt accent.
    pub fn dark() -> Self {
        Self::build(
            true,
            ThemeMode::Dark,
            ThemePalette::Graphite,
            ThemeAccent::PaletteDefault,
            None,
        )
    }

    /// Graphite light palette (default) with Cobalt accent.
    #[allow(dead_code)]
    pub fn light() -> Self {
        Self::build(
            false,
            ThemeMode::Light,
            ThemePalette::Graphite,
            ThemeAccent::PaletteDefault,
            None,
        )
    }

    /// Builds a theme for an explicit polarity, palette, accent, and optional lightbar RGB.
    /// Used both for runtime resolution and for live mini preview cards in Settings.
    pub fn preview(
        is_dark: bool,
        palette: ThemePalette,
        accent: ThemeAccent,
        lightbar_rgb: Option<[u8; 3]>,
    ) -> Self {
        let mode = if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Self::build(is_dark, mode, palette, accent, lightbar_rgb)
    }

    /// Returns the swatch preview hex for a curated `ThemeAccent` in the given polarity.
    pub fn accent_swatch_hex(accent: ThemeAccent, palette: ThemePalette, is_dark: bool) -> u32 {
        let resolved = match accent {
            ThemeAccent::PaletteDefault => palette.default_accent(),
            other => other,
        };
        AccentTokens::curated(resolved, is_dark).default
    }

    fn build(
        is_dark: bool,
        mode: ThemeMode,
        palette: ThemePalette,
        accent: ThemeAccent,
        lightbar_rgb: Option<[u8; 3]>,
    ) -> Self {
        let s = SurfaceRamp::for_palette(palette, is_dark);

        let (accent_tokens, accent_from_lightbar) = match accent {
            ThemeAccent::PaletteDefault => (
                AccentTokens::curated(palette.default_accent(), is_dark),
                false,
            ),
            ThemeAccent::MatchLightbar => match lightbar_rgb
                .and_then(|rgb| AccentTokens::from_lightbar(rgb, is_dark))
            {
                Some(tok) => (tok, true),
                None => (
                    AccentTokens::curated(palette.default_accent(), is_dark),
                    false,
                ),
            },
            other => (AccentTokens::curated(other, is_dark), false),
        };

        let (bg_popover, bg_control, bg_selected_subtle) = if is_dark {
            (s.gray_75, s.gray_100, color_alpha(s.gray_800, 0x0F))
        } else {
            (s.gray_25, s.gray_25, color_alpha(s.gray_900, 0x0D))
        };

        let (
            ds_shell_top,
            ds_shell_mid,
            ds_shell_bot,
            ds_touchpad_top,
            ds_touchpad_bot,
            zone_secondary,
            zone_blue,
        ) = if is_dark {
            (
                0xD6DBE3, 0xBBC2CD, 0x9199A8, 0xCBD1DB, 0xADB4C2, 0x94A0B4, 0x3B82F6,
            )
        } else {
            (
                0xE8EBF0, 0xD4D8E0, 0xB4BAC4, 0xDFE3EA, 0xC6CBD4, 0x64748B, 0x2563EB,
            )
        };

        Self {
            is_dark,
            mode,
            palette,
            accent,
            accent_from_lightbar,
            gray_25: s.gray_25,
            gray_50: s.gray_50,
            gray_75: s.gray_75,
            gray_100: s.gray_100,
            gray_200: s.gray_200,
            gray_300: s.gray_300,
            gray_400: s.gray_400,
            gray_500: s.gray_500,
            gray_600: s.gray_600,
            gray_700: s.gray_700,
            gray_800: s.gray_800,
            gray_900: s.gray_900,

            accent_default: accent_tokens.default,
            accent_hover: accent_tokens.hover,
            accent_down: accent_tokens.down,
            accent_subtle: accent_tokens.subtle,
            accent_fg: accent_tokens.fg,
            focus_ring: accent_tokens.focus_ring,

            informative: accent_tokens.default,
            positive: s.positive,
            notice: s.notice,
            negative: s.negative,
            neutral_dot: s.gray_600,

            warn_surface: s.warn_surface,
            warn_border: s.warn_border,
            danger_surface: s.danger_surface,
            danger_surface_hover: s.danger_surface_hover,
            danger_border: s.danger_border,
            close_hover: 0xC42B1C,

            bg_outer: s.bg_outer,
            bg_canvas: s.gray_50,
            bg_panel: s.gray_75,
            bg_popover,
            bg_control,
            bg_control_hover: s.gray_200,
            bg_selected_subtle,
            border_divider: s.gray_300,
            border_field: s.gray_500,
            border_field_hover: s.gray_600,

            text_heading: s.gray_900,
            text_primary: s.gray_800,
            text_secondary: s.gray_700,
            text_muted: s.gray_600,

            ds_shell_top,
            ds_shell_mid,
            ds_shell_bot,
            ds_touchpad_top,
            ds_touchpad_bot,
            zone_secondary,
            zone_blue,
        }
    }

    /// Resolves a [`ThemeMode`], [`ThemePalette`], and [`ThemeAccent`] against the
    /// platform [`WindowAppearance`] and optional active lightbar RGB.
    pub fn resolve(
        mode: ThemeMode,
        palette: ThemePalette,
        accent: ThemeAccent,
        lightbar_rgb: Option<[u8; 3]>,
        appearance: WindowAppearance,
    ) -> Self {
        let use_dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => matches!(
                appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        Self::build(use_dark, mode, palette, accent, lightbar_rgb)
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

fn rgb_to_hsl(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) * 0.5;
    if delta < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = delta / (1.0 - (2.0 * l - 1.0).abs()).max(1e-6);
    let h = if (max - r).abs() < 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = l - c * 0.5;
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

fn relative_luminance_hex(hex: u32) -> f64 {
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

fn contrast_ratio_hex(a: u32, b: u32) -> f64 {
    let la = relative_luminance_hex(a);
    let lb = relative_luminance_hex(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_resolve_respects_mode_and_os_appearance() {
        let d = Theme::resolve(
            ThemeMode::Dark,
            ThemePalette::MidnightSlate,
            ThemeAccent::PaletteDefault,
            None,
            WindowAppearance::Light,
        );
        assert!(d.is_dark);
        assert_eq!(d.mode, ThemeMode::Dark);
        assert_eq!(d.palette, ThemePalette::MidnightSlate);

        let l = Theme::resolve(
            ThemeMode::Light,
            ThemePalette::Catppuccin,
            ThemeAccent::PaletteDefault,
            None,
            WindowAppearance::Dark,
        );
        assert!(!l.is_dark);
        assert_eq!(l.mode, ThemeMode::Light);
        assert_eq!(l.palette, ThemePalette::Catppuccin);

        let sys_dark = Theme::resolve(
            ThemeMode::System,
            ThemePalette::Obsidian,
            ThemeAccent::PaletteDefault,
            None,
            WindowAppearance::Dark,
        );
        assert!(sys_dark.is_dark);
        assert_eq!(sys_dark.mode, ThemeMode::System);

        let sys_light = Theme::resolve(
            ThemeMode::System,
            ThemePalette::Graphite,
            ThemeAccent::PaletteDefault,
            None,
            WindowAppearance::Light,
        );
        assert!(!sys_light.is_dark);
        assert_eq!(sys_light.mode, ThemeMode::System);
    }

    #[test]
    fn all_palettes_and_curated_accents_meet_contrast_targets() {
        for palette in ThemePalette::ALL {
            for is_dark in [true, false] {
                for accent in ThemeAccent::SWATCHES
                    .into_iter()
                    .chain([ThemeAccent::PaletteDefault])
                {
                    let theme = Theme::preview(is_dark, palette, accent, None);
                    let tag = format!(
                        "{:?}/{}/{:?}",
                        palette,
                        if is_dark { "dark" } else { "light" },
                        accent
                    );
                    for bg in [theme.bg_canvas, theme.bg_panel, theme.bg_control] {
                        assert!(
                            contrast_ratio_hex(theme.text_primary, bg) >= 7.0,
                            "{tag}: text_primary contrast too low on #{bg:06x}"
                        );
                        assert!(
                            contrast_ratio_hex(theme.text_secondary, bg) >= 4.5,
                            "{tag}: text_secondary contrast too low on #{bg:06x}"
                        );
                    }
                    assert!(
                        contrast_ratio_hex(theme.accent_fg, theme.accent_default) >= 4.0,
                        "{tag}: accent_fg contrast too low on #{:06x}",
                        theme.accent_default
                    );
                }
            }
        }
    }

    #[test]
    fn match_lightbar_clamps_extreme_colors_and_falls_back_on_dark() {
        for is_dark in [true, false] {
            let fallback = Theme::preview(
                is_dark,
                ThemePalette::Catppuccin,
                ThemeAccent::MatchLightbar,
                Some([0, 0, 0]),
            );
            assert!(!fallback.accent_from_lightbar);
            let expected = Theme::preview(
                is_dark,
                ThemePalette::Catppuccin,
                ThemeAccent::PaletteDefault,
                None,
            );
            assert_eq!(fallback.accent_default, expected.accent_default);

            for sample in [
                [0, 96, 255],
                [255, 255, 0],
                [255, 0, 0],
                [0, 255, 128],
                [255, 255, 255],
                [40, 0, 120],
            ] {
                let themed = Theme::preview(
                    is_dark,
                    ThemePalette::MidnightSlate,
                    ThemeAccent::MatchLightbar,
                    Some(sample),
                );
                assert!(themed.accent_from_lightbar);
                assert!(
                    contrast_ratio_hex(themed.accent_fg, themed.accent_default) >= 4.5,
                    "lightbar {sample:?} (is_dark={is_dark}) produced low-contrast accent #{:06x}",
                    themed.accent_default
                );
            }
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
