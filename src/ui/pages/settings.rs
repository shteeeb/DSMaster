use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, BoxShadow, Context, Div, ElementId, FontWeight, IntoElement,
    RenderOnce, SharedString, Window, div, ease_out_quint, point, prelude::*, px,
};

use super::page_header;
use crate::drivers::{DriverInstallPhase, DriverKind};
use crate::engine::Engine;
use crate::engine::profiles_store::{
    AppConfig, ControllerAppearance, ThemeAccent, ThemeMode, ThemePalette, config_path,
    load_config, open_config_dir, save_config,
};
use crate::protocol::Transport;
use crate::startup::set_run_at_startup;
use crate::ui::platform_text;
use crate::ui::spectrum::{
    MotionPrefs, SpActionButton, SpActionGroup, SpButton, SpDivider, SpInlineAlert, SpPicker,
    SpSection, SpSegmentedControl, SpSettingRow, SpSlider, SpStatusLight, SpSwatch, SpSwitch,
    SpTabItem, SpTabs, StatusTone, motion::lerp_color,
};
use crate::ui::theme::{FONT_MONO, Theme, color, color_alpha, hsla_alpha, rgb_to_u32};
use crate::ui::widgets::text_tooltip;
use crate::ui::{
    ActiveSlider, DsMasterView, NOTICE_ERROR_TTL, NOTICE_TTL, SettingsTab,
    format_connected_notification_body, native_window, toast,
};
use crate::updater::{CURRENT_VERSION, open_release_url};

struct PaletteCardAnimState {
    last_selected: bool,
    anim_gen: u64,
}

type PaletteCardClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// Miniature DSMaster app-preview card for selecting a [`ThemePalette`] with a crisp
/// Spectrum selection-ring and indicator-dot animation (`140ms`, `ease_out_quint`).
#[derive(IntoElement)]
struct PalettePreviewCard {
    id: ElementId,
    palette: ThemePalette,
    card_theme: Theme,
    selected: bool,
    on_click: PaletteCardClick,
}

impl RenderOnce for PalettePreviewCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduced = MotionPrefs::reduced(cx);
        let card_id = self.id.clone();
        let card_theme = self.card_theme;
        let selected = self.selected;
        let palette = self.palette;
        let on_click = self.on_click;

        let state_key = ElementId::NamedChild(Box::new(card_id.clone()), "pal-sel".into());
        let state = window.use_keyed_state(state_key, cx, |_, _| PaletteCardAnimState {
            last_selected: selected,
            anim_gen: 0,
        });
        let anim_gen = state.update(cx, |s, _| {
            if s.last_selected != selected {
                s.last_selected = selected;
                s.anim_gen = s.anim_gen.wrapping_add(1).max(1);
            }
            s.anim_gen
        });

        let build_card = move |p: f32| {
            let p = p.clamp(0.0, 1.0);
            let border_col = lerp_color(card_theme.border_divider, card_theme.accent_default, p);
            let ring_alpha = (p * 255.0).round().clamp(0.0, 255.0) as u8;
            let dot_size = (6.0 * p).max(0.0);

            div()
                .id(card_id.clone())
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .p(px(10.0))
                .rounded(px(10.0))
                .bg(color(card_theme.bg_canvas))
                .border_1()
                .border_color(color(border_col))
                .when(p > 0.02, |d| {
                    d.shadow(vec![BoxShadow {
                        color: hsla_alpha(card_theme.accent_default, ring_alpha),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(1.0 * p),
                    }])
                })
                .when(!selected, |d| {
                    d.hover(|s| s.border_color(color(card_theme.border_field)))
                })
                .cursor_pointer()
                .on_click({
                    let on_click = on_click.clone();
                    move |_, window, cx| on_click(window, cx)
                })
                // Miniature DSMaster shell mockup rendered in this palette's live tokens
                .child(
                    div()
                        .w_full()
                        .h(px(68.0))
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        // Mini sidebar
                        .child(
                            div()
                                .w(px(30.0))
                                .h_full()
                                .flex_shrink_0()
                                .rounded(px(5.0))
                                .bg(color(card_theme.gray_25))
                                .border_1()
                                .border_color(color(card_theme.border_divider))
                                .p(px(4.5))
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(7.0))
                                        .rounded(px(2.5))
                                        .bg(color(card_theme.gray_200))
                                        .flex()
                                        .items_center()
                                        .pl(px(1.5))
                                        .child(
                                            div()
                                                .w(px(2.0))
                                                .h(px(4.5))
                                                .rounded_full()
                                                .bg(color(card_theme.accent_default)),
                                        ),
                                )
                                .child(
                                    div()
                                        .w(px(15.0))
                                        .h(px(3.5))
                                        .rounded_full()
                                        .bg(color(card_theme.gray_500)),
                                )
                                .child(
                                    div()
                                        .w(px(11.0))
                                        .h(px(3.5))
                                        .rounded_full()
                                        .bg(color(card_theme.gray_400)),
                                ),
                        )
                        // Mini content area
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .h_full()
                                .flex()
                                .flex_col()
                                .justify_between()
                                .py(px(1.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(5.0))
                                        .child(
                                            div()
                                                .w(px(46.0))
                                                .h(px(5.5))
                                                .rounded_full()
                                                .bg(color(card_theme.text_heading)),
                                        )
                                        .child(
                                            div()
                                                .w(px(74.0))
                                                .max_w_full()
                                                .h(px(4.0))
                                                .rounded_full()
                                                .bg(color(card_theme.text_muted)),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .rounded(px(6.0))
                                        .bg(color(card_theme.bg_panel))
                                        .border_1()
                                        .border_color(color(card_theme.border_divider))
                                        .px(px(7.0))
                                        .py(px(6.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .w(px(20.0))
                                                .h(px(8.0))
                                                .rounded(px(3.0))
                                                .bg(color(card_theme.accent_default))
                                                .flex_shrink_0(),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .h(px(4.0))
                                                .rounded_full()
                                                .bg(color(card_theme.gray_500)),
                                        ),
                                ),
                        ),
                )
                // Palette name & variant caption
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(color(card_theme.text_heading))
                                .whitespace_nowrap()
                                .child(palette.label()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(5.0))
                                .flex_shrink_0()
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(color(card_theme.text_muted))
                                        .whitespace_nowrap()
                                        .child(palette.variant_label(card_theme.is_dark)),
                                )
                                .when(dot_size > 0.2, |d| {
                                    d.child(
                                        div()
                                            .size(px(dot_size))
                                            .rounded_full()
                                            .bg(color_alpha(card_theme.accent_default, ring_alpha)),
                                    )
                                }),
                        ),
                )
        };

        if anim_gen > 0 && !reduced {
            let anim_id = ElementId::NamedChild(
                Box::new(self.id),
                format!("pal-ring-{anim_gen}").into(),
            );
            // Drive ring & dot smoothly from 0..1 on select and 1..0 on deselect.
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .with_animation(
                    anim_id,
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    move |wrapper, t| {
                        let p = if selected { t } else { 1.0 - t };
                        wrapper.child(build_card(p))
                    },
                )
                .into_any_element()
        } else {
            build_card(if selected { 1.0 } else { 0.0 }).into_any_element()
        }
    }
}

impl DsMasterView {
    /// Page: Settings (General/Appearance, Drivers, Integrations, Updates & data)
    pub(crate) fn render_settings_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let bg_on = self.config.work_in_background;
        let start_min_on = self.config.start_minimized;
        let sep_batt_tray_on = self.config.separate_battery_tray_icon;
        let startup_on = self.run_at_startup;
        #[cfg(target_os = "macos")]
        let (macos_input_ok, macos_ax_ok) = (
            crate::drivers::input_monitoring_granted(),
            crate::drivers::accessibility_granted(),
        );
        #[cfg(target_os = "macos")]
        let all_drivers_ok = macos_input_ok && macos_ax_ok;
        #[cfg(not(target_os = "macos"))]
        let all_drivers_ok =
            self.vigem_available && self.hidhide_available && self.vds_available;

        let hardware_summary = if let Some(s) = self.selected_snapshot() {
            let model = if s.is_edge {
                "DualSense Edge"
            } else {
                "DualSense"
            };
            let tr = match s.transport {
                Transport::Usb => "USB",
                Transport::Bluetooth => "BT",
            };
            if self.handles.len() > 1 {
                format!("{} connected · {model} ({tr})", self.handles.len())
            } else {
                format!("{model} ({tr})")
            }
        } else {
            "None detected".to_owned()
        };

        let no_tray_host = cfg!(target_os = "linux") && !native_window::tray_host_available();

        let cur_theme_idx = ThemeMode::ALL
            .iter()
            .position(|&m| m == self.config.theme_mode)
            .unwrap_or(0);
        let cur_palette = self.config.theme_palette;
        let cur_accent = self.config.theme_accent;
        let live_lightbar_rgb = self.active_lightbar_accent_rgb();
        let cur_appearance = self.config.controller_appearance;
        let cur_appear_idx = ControllerAppearance::ALL
            .iter()
            .position(|&a| a == cur_appearance)
            .unwrap_or(0);
        let active_accent_tag = match cur_accent {
            ThemeAccent::PaletteDefault => cur_palette.default_accent().label(),
            ThemeAccent::MatchLightbar if theme.accent_from_lightbar => "Lightbar",
            ThemeAccent::MatchLightbar => cur_palette.default_accent().label(),
            other => other.label(),
        };
        let active_palette_label = format!(
            "{} · {active_accent_tag}",
            cur_palette.full_label(theme.is_dark)
        );

        let mut palette_cards_row = div().w_full().flex().flex_row().gap(px(10.0));
        for (idx, palette) in ThemePalette::ALL.into_iter().enumerate() {
            let selected = palette == cur_palette;
            let card_theme =
                Theme::preview(theme.is_dark, palette, cur_accent, live_lightbar_rgb);
            let view = view_weak.clone();
            palette_cards_row = palette_cards_row.child(PalettePreviewCard {
                id: ("set-palette-card", idx).into(),
                palette,
                card_theme,
                selected,
                on_click: Rc::new(move |window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.set_theme_palette(palette, window, cx);
                    });
                }),
            });
        }

        let palette_picker_block = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(theme.text_primary))
                            .child("Color palette"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(color(theme.text_muted))
                            .child("Each card previews DSMaster in that palette."),
                    ),
            )
            .child(palette_cards_row);

        let default_accent_dot_hex =
            Theme::accent_swatch_hex(ThemeAccent::PaletteDefault, cur_palette, theme.is_dark);
        let lightbar_dot_hex = live_lightbar_rgb
            .map(rgb_to_u32)
            .unwrap_or(default_accent_dot_hex);
        let dot_chip = |hex: u32| {
            div()
                .size(px(8.0))
                .rounded_full()
                .bg(color(hex))
                .border_1()
                .border_color(color_alpha(0xFFFFFF, if theme.is_dark { 0x38 } else { 0x20 }))
        };

        let mut accent_controls = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .flex_shrink_0()
            .child(
                SpActionButton::new("set-accent-default")
                    .label("Default")
                    .icon(dot_chip(default_accent_dot_hex))
                    .small()
                    .selected(cur_accent == ThemeAccent::PaletteDefault)
                    .tooltip(text_tooltip(format!(
                        "Use {}'s signature accent ({})",
                        cur_palette.label(),
                        cur_palette.default_accent().label()
                    )))
                    .on_click({
                        let view = view_weak.clone();
                        move |window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.set_theme_accent(ThemeAccent::PaletteDefault, window, cx);
                            });
                        }
                    }),
            );

        for (i, acc) in ThemeAccent::SWATCHES.into_iter().enumerate() {
            let sw_hex = Theme::accent_swatch_hex(acc, cur_palette, theme.is_dark);
            accent_controls = accent_controls.child(
                div()
                    .id(("set-accent-sw-tip", i))
                    .tooltip(text_tooltip(acc.label()))
                    .child(
                        SpSwatch::new(("set-accent-sw", i), sw_hex)
                            .size_px(22.0)
                            .selected(cur_accent == acc)
                            .on_click({
                                let view = view_weak.clone();
                                move |window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_theme_accent(acc, window, cx);
                                    });
                                }
                            }),
                    ),
            );
        }

        accent_controls = accent_controls.child(
            SpActionButton::new("set-accent-lightbar")
                .label("Lightbar")
                .icon(dot_chip(lightbar_dot_hex))
                .small()
                .selected(cur_accent == ThemeAccent::MatchLightbar)
                .tooltip(text_tooltip(
                    "Derive a contrast-safe accent from your active profile's lightbar color",
                ))
                .on_click({
                    let view = view_weak.clone();
                    move |window, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.set_theme_accent(ThemeAccent::MatchLightbar, window, cx);
                        });
                    }
                }),
        );

        let accent_desc = match cur_accent {
            ThemeAccent::MatchLightbar if theme.accent_from_lightbar => {
                "Matching your active profile's lightbar color (contrast-adjusted)"
            }
            ThemeAccent::MatchLightbar => {
                "Using palette default — enable a static or reactive lightbar color in Lighting"
            }
            ThemeAccent::PaletteDefault => "Using the active palette's signature accent color",
            _ => "Applied across switches, sliders, active tabs, and focus rings",
        };

        let appearance_card = SpSection::new("Appearance")
            .subtitle("Color palette, accent, OS theme following, and popup controller artwork")
            .action(SpStatusLight::new(
                active_palette_label,
                StatusTone::Informative,
            ))
            .child(
                SpSettingRow::new(
                    "Appearance mode",
                    SpSegmentedControl::new(
                        "set-theme-mode",
                        ThemeMode::ALL.iter().map(|m| m.label()).collect(),
                    )
                    .selected(cur_theme_idx)
                    .on_select({
                        let view = view_weak.clone();
                        move |idx, window, cx| {
                            if let Some(&mode) = ThemeMode::ALL.get(idx) {
                                let _ = view.update(cx, |this, cx| {
                                    this.set_theme_mode(mode, window, cx);
                                });
                            }
                        }
                    }),
                )
                .description("Switch between Dark, Light, or automatically follow your OS"),
            )
            .child(SpDivider::horizontal())
            .child(palette_picker_block)
            .child(SpDivider::horizontal())
            .child(SpSettingRow::new("Accent color", accent_controls).description(accent_desc))
            .child(SpDivider::horizontal())
            .child(
                SpSettingRow::new(
                    "Popup controller artwork",
                    SpPicker::new(
                        "set-ctrl-appearance",
                        ControllerAppearance::ALL
                            .iter()
                            .map(|a| a.label())
                            .collect(),
                    )
                    .selected(cur_appear_idx)
                    .min_w(px(176.0))
                    .on_select({
                        let view = view_weak.clone();
                        move |idx, _, cx| {
                            if let Some(&opt) = ControllerAppearance::ALL.get(idx) {
                                let _ = view.update(cx, |this, cx| {
                                    this.config.controller_appearance = opt;
                                    this.commit_config(cx);
                                    let payload = this.sample_toast_payload(false);
                                    this.show_connection_popup(payload, cx);
                                });
                            }
                        }
                    }),
                )
                .description(
                    "Auto detects DualSense vs Edge; pick White/Black or override manually",
                ),
            )
            .child(SpDivider::horizontal())
            .child(
                SpSettingRow::new(
                    "Reduce motion",
                    SpSwitch::new("set-reduce-motion-sw", self.config.reduce_motion)
                        .emphasized(true)
                        .on_change({
                            let view = view_weak.clone();
                            move |checked, _, cx| {
                                MotionPrefs::set_reduced(cx, checked);
                                let _ = view.update(cx, |this, cx| {
                                    this.config.reduce_motion = checked;
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description("Disable control slides, card staggers, and subtle UI transitions"),
            );

        let startup_card = SpSection::new("Startup & tray")
            .when_some(no_tray_host.then_some(()), |sec, ()| {
                sec.child(
                    SpInlineAlert::new("No system tray detected", StatusTone::Notice).body(
                        "Closing the window will quit DSMaster instead of hiding to the tray.",
                    ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        SpSettingRow::new(
                            "Work in background",
                            SpSwitch::new("set-bg-sw", bg_on)
                                .emphasized(true)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.work_in_background = checked;
                                            if !checked {
                                                this.config.start_minimized = false;
                                            }
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description("Keep running in the system tray when closing the window"),
                    )
                    .child(
                        SpSettingRow::new(
                            "Start minimized",
                            SpSwitch::new("set-min-sw", start_min_on).on_change({
                                let view = view_weak.clone();
                                move |checked, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.config.start_minimized = checked;
                                        if checked {
                                            this.config.work_in_background = true;
                                        }
                                        this.commit_config(cx);
                                    });
                                }
                            }),
                        )
                        .description("Launch silently into the system tray at startup"),
                    )
                    .child(
                        SpSettingRow::new(
                            "Separate battery tray icon",
                            SpSwitch::new("set-sep-batt-tray-sw", sep_batt_tray_on).on_change({
                                let view = view_weak.clone();
                                move |checked, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.config.separate_battery_tray_icon = checked;
                                        this.commit_config(cx);
                                    });
                                }
                            }),
                        )
                        .description(platform_text::SEPARATE_BATTERY_TRAY_DESC),
                    )
                    .child(
                        SpSettingRow::new(
                            platform_text::RUN_AT_STARTUP_TITLE,
                            SpSwitch::new("set-startup-sw", startup_on).on_change({
                                let view = view_weak.clone();
                                move |next, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        match set_run_at_startup(next) {
                                            Ok(()) => {
                                                this.run_at_startup = next;
                                                this.clear_status_notice();
                                            }
                                            Err(e) => {
                                                this.set_status_notice(
                                                    format!(
                                                        "{}: {e}",
                                                        platform_text::RUN_AT_STARTUP_ERROR_PREFIX
                                                    ),
                                                    Some(NOTICE_ERROR_TTL),
                                                );
                                            }
                                        }
                                        cx.notify();
                                    });
                                }
                            }),
                        )
                        .description(platform_text::RUN_AT_STARTUP_DESC),
                    ),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        SpButton::new("set-hide-tray", "Hide to tray")
                            .secondary()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.hide_to_tray(window, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        SpButton::new("set-quit", "Quit DSMaster")
                            .negative()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.quit_app(cx);
                                    });
                                }
                            }),
                    ),
            );

        // --- Drivers tab ---
        let active_install = self
            .driver_install
            .as_ref()
            .map(|job| (job.kind, job.phase()));
        let any_installing = active_install.is_some();

        let driver_row_control =
            |kind: DriverKind, installed: bool, btn_id: &'static str| -> Div {
                if installed {
                    return div().child(SpStatusLight::new(
                        platform_text::DRIVER_STATUS_OK,
                        StatusTone::Positive,
                    ));
                }
                if let Some((active_kind, phase)) = active_install.as_ref()
                    && *active_kind == kind
                {
                    let label = match phase {
                        DriverInstallPhase::Downloading => platform_text::DRIVER_PHASE_DOWNLOADING,
                        DriverInstallPhase::RunningInstaller => platform_text::DRIVER_PHASE_RUNNING,
                        DriverInstallPhase::Finished(_) => "Finishing…",
                    };
                    return div().child(SpStatusLight::new(label, StatusTone::Informative));
                }

                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .flex_shrink_0()
                    .child(SpStatusLight::new(
                        platform_text::DRIVER_STATUS_MISSING,
                        StatusTone::Negative,
                    ))
                    .child(
                        SpButton::new(btn_id, platform_text::DRIVER_INSTALL_BUTTON)
                            .accent()
                            .small()
                            .disabled(any_installing)
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.start_driver_install(kind, cx);
                                    });
                                }
                            }),
                    )
            };

        let drivers_alert = if let Some((kind, phase)) = active_install.as_ref() {
            let msg = match phase {
                DriverInstallPhase::Downloading => {
                    platform_text::driver_footer_downloading(kind.display_name())
                }
                DriverInstallPhase::RunningInstaller => {
                    platform_text::driver_footer_running(kind.display_name())
                }
                DriverInstallPhase::Finished(_) => {
                    format!("Refreshing {} status…", kind.display_name())
                }
            };
            let alert_title = if cfg!(windows) {
                "Installing driver"
            } else {
                "Setting up permissions"
            };
            Some(SpInlineAlert::new(alert_title, StatusTone::Informative).body(msg))
        } else if all_drivers_ok {
            None
        } else {
            Some(
                SpInlineAlert::new("Action recommended", StatusTone::Notice)
                    .body(platform_text::DRIVERS_MISSING_HINT),
            )
        };

        #[cfg(target_os = "macos")]
        let driver_rows = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                SpSettingRow::new(
                    platform_text::HIDHIDE_ROW_TITLE,
                    driver_row_control(DriverKind::HidHide, macos_input_ok, "drv-inst-hidhide"),
                )
                .description(platform_text::HIDHIDE_ROW_DESC),
            )
            .child(
                SpSettingRow::new(
                    platform_text::VIGEM_ROW_TITLE,
                    driver_row_control(DriverKind::VigemBus, macos_ax_ok, "drv-inst-vigem"),
                )
                .description(platform_text::VIGEM_ROW_DESC),
            )
            .child(
                SpSettingRow::new(
                    platform_text::VDS_ROW_TITLE,
                    SpStatusLight::new("Not supported", StatusTone::Neutral),
                )
                .description(platform_text::VDS_ROW_DESC),
            );
        #[cfg(not(target_os = "macos"))]
        let driver_rows = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                SpSettingRow::new(
                    platform_text::VIGEM_ROW_TITLE,
                    driver_row_control(
                        DriverKind::VigemBus,
                        self.vigem_available,
                        "drv-inst-vigem",
                    ),
                )
                .description(platform_text::VIGEM_ROW_DESC),
            )
            .child(
                SpSettingRow::new(
                    platform_text::HIDHIDE_ROW_TITLE,
                    driver_row_control(
                        DriverKind::HidHide,
                        self.hidhide_available,
                        "drv-inst-hidhide",
                    ),
                )
                .description(platform_text::HIDHIDE_ROW_DESC),
            )
            .child(
                SpSettingRow::new(
                    platform_text::VDS_ROW_TITLE,
                    driver_row_control(
                        DriverKind::UsbipWin2,
                        self.vds_available,
                        "drv-inst-usbip",
                    ),
                )
                .description(platform_text::VDS_ROW_DESC),
            );

        let drivers_card = SpSection::new(platform_text::DRIVERS_CARD_TITLE)
            .action(
                SpButton::new("set-recheck-drv", "Recheck")
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.recheck_drivers();
                                this.sync_tray_state();
                                this.set_status_notice(
                                    platform_text::DRIVERS_REFRESHED_NOTICE,
                                    Some(NOTICE_TTL),
                                );
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                driver_rows
                    .child(SpDivider::horizontal())
                    .child(
                        SpSettingRow::new(
                            "Active hardware",
                            SpStatusLight::new(
                                hardware_summary,
                                if self.handles.is_empty() {
                                    StatusTone::Neutral
                                } else {
                                    StatusTone::Positive
                                },
                            ),
                        )
                        .description("Controllers currently detected over USB or Bluetooth"),
                    ),
            )
            .when_some(drivers_alert, |sec, alert| sec.child(alert));

        // --- Updates & data tab ---
        let cfg_path_str = config_path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| platform_text::CONFIG_PATH_FALLBACK.to_owned());

        let config_card = SpSection::new("Configuration & data")
            .subtitle("Profiles and app preferences are saved locally in TOML format")
            .child(
                div()
                    .px_3()
                    .py_2()
                    .rounded(px(6.0))
                    .bg(color(theme.bg_control))
                    .border_1()
                    .border_color(color(theme.border_divider))
                    .font_family(FONT_MONO)
                    .text_size(px(12.5))
                    .text_color(color(theme.text_secondary))
                    .child(cfg_path_str),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                SpButton::new("set-open-cfg", "Open config folder")
                                    .secondary()
                                    .small()
                                    .on_click({
                                        let view = view_weak.clone();
                                        move |_, cx| {
                                            if let Err(e) = open_config_dir() {
                                                let _ = view.update(cx, |this, cx| {
                                                    this.set_status_notice(
                                                        format!("Failed to open folder: {e}"),
                                                        Some(NOTICE_ERROR_TTL),
                                                    );
                                                    cx.notify();
                                                });
                                            }
                                        }
                                    }),
                            )
                            .child(
                                SpButton::new("set-reload-cfg", "Reload from disk")
                                    .secondary()
                                    .small()
                                    .on_click({
                                        let view = view_weak.clone();
                                        move |window, cx| {
                                            let _ = view.update(cx, |this, cx| {
                                                this.config = load_config();
                                                this.sync_theme(window.appearance(), cx);
                                                this.sync_picker_hsv();
                                                if let Some(engine) = &this.engine {
                                                    engine.apply_config(&this.config);
                                                    if this.hidhide_available {
                                                        let _ = engine.set_cloak_enabled(
                                                            this.config.cloak_physical,
                                                        );
                                                    }
                                                }
                                                this.sync_tray_state();
                                                this.set_status_notice(
                                                    "Configuration reloaded",
                                                    Some(NOTICE_TTL),
                                                );
                                                cx.refresh_windows();
                                            });
                                        }
                                    }),
                            ),
                    )
                    .child(
                        SpButton::new("set-reset-cfg", "Reset all settings")
                            .negative()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.config = AppConfig::default();
                                        this.sync_theme(window.appearance(), cx);
                                        this.sync_picker_hsv();
                                        if let Some(engine) = &this.engine {
                                            engine.apply_config(&this.config);
                                            if this.hidhide_available {
                                                let _ = engine.set_cloak_enabled(false);
                                            }
                                        }
                                        let _ = save_config(&this.config);
                                        this.sync_tray_state();
                                        this.set_status_notice(
                                            "Settings reset to defaults",
                                            Some(NOTICE_TTL),
                                        );
                                        cx.refresh_windows();
                                    });
                                }
                            }),
                    ),
            );

        let checking_updates = self.update_check.is_some();
        let active_upd_phase = self.update_install_label();
        let updates_busy = checking_updates || active_upd_phase.is_some();

        let check_action = if updates_busy {
            div()
                .child(SpStatusLight::new(
                    if checking_updates {
                        "Checking…"
                    } else {
                        active_upd_phase.unwrap_or("Updating…")
                    },
                    StatusTone::Informative,
                ))
                .into_any_element()
        } else {
            SpButton::new("set-check-updates", "Check now")
                .secondary()
                .small()
                .on_click({
                    let view = view_weak.clone();
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.start_update_check(true, cx);
                        });
                    }
                })
                .into_any_element()
        };

        let mut version_badges = div().flex().items_center().gap_3();
        if let Some(msg) = self.update_status_text.as_ref() {
            let tone = if self.available_update.is_none() && msg.starts_with("Up to date") {
                StatusTone::Positive
            } else {
                StatusTone::Informative
            };
            version_badges = version_badges.child(SpStatusLight::new(msg.clone(), tone));
        }
        version_badges = version_badges.child(
            div()
                .px_2p5()
                .py(px(3.0))
                .rounded(px(6.0))
                .bg(color(theme.bg_control))
                .border_1()
                .border_color(color(theme.border_divider))
                .font_family(FONT_MONO)
                .text_size(px(12.5))
                .text_color(color(theme.text_secondary))
                .child(format!("v{CURRENT_VERSION}")),
        );
        if let Some(rel) = self.available_update.as_ref() {
            version_badges = version_badges.child(
                div()
                    .px_2p5()
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .bg(theme.accent_subtle)
                    .border_1()
                    .border_color(color(theme.accent_default))
                    .font_family(FONT_MONO)
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.accent_default))
                    .child(format!("→ v{}", rel.version)),
            );
        }

        let update_release_banner = self.available_update.as_ref().map(|rel| {
            let release_url = rel.release_url.clone();
            let mut actions = div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    SpButton::new("set-release-notes", "Release notes")
                        .secondary()
                        .small()
                        .on_click({
                            let view = view_weak.clone();
                            move |_, cx| {
                                if let Err(err) = open_release_url(&release_url) {
                                    let _ = view.update(cx, |this, cx| {
                                        this.set_status_notice(err, Some(NOTICE_ERROR_TTL));
                                        cx.notify();
                                    });
                                }
                            }
                        }),
                );
            if let Some(label) = active_upd_phase {
                actions = actions.child(SpStatusLight::new(label, StatusTone::Informative));
            } else {
                actions = actions.child(
                    SpButton::new("set-install-update", "Update & restart")
                        .accent()
                        .small()
                        .on_click({
                            let view = view_weak.clone();
                            move |_, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.start_update_install(cx);
                                });
                            }
                        }),
                );
            }
            SpInlineAlert::new(
                format!("DSMaster v{} is ready", rel.version),
                StatusTone::Informative,
            )
            .body("Verified via GitHub Releases SHA-256 checksums.")
            .action(actions)
        });

        let updates_card = SpSection::new("Updates")
            .action(check_action)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        SpSettingRow::new(
                            "Check for updates on startup",
                            SpSwitch::new("set-auto-upd-sw", self.config.auto_check_updates)
                                .emphasized(true)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.auto_check_updates = checked;
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description("Quietly check GitHub Releases for new DSMaster versions"),
                    )
                    .child(
                        SpSettingRow::new("Installed version", version_badges)
                            .description("Source: GitHub Releases (tassak-dozu/DSMaster)"),
                    ),
            )
            .when_some(update_release_banner, |sec, alert| sec.child(alert));

        // --- Notifications card (General tab) ---
        let notif_on = self.config.notifications_enabled;
        let notif_conn_on = self.config.notify_connect_disconnect;
        let notif_low_on = self.config.notify_low_battery;
        let custom_popup_on = self.config.custom_popup_notifications;
        let popup_sound_on = self.config.popup_sound_enabled;
        let popup_sound_active = custom_popup_on && popup_sound_on;
        let cur_popup_volume = self.config.popup_volume_percent.min(100);
        let cur_popup_scale = self.config.popup_scale_percent.clamp(50, 200);
        let popup_vol_dragging = self
            .active_slider
            .is_some_and(|(s, _, _)| s == ActiveSlider::PopupVolume);

        let mut scale_group = SpActionGroup::new().child(
            SpActionButton::new("set-popup-scale-dec")
                .label("−")
                .small()
                .on_click({
                    let view = view_weak.clone();
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            let cur = this.config.popup_scale_percent.clamp(50, 200);
                            this.config.popup_scale_percent = cur.saturating_sub(10).max(50);
                            this.commit_config(cx);
                            let payload = this.sample_toast_payload(false);
                            this.show_connection_popup(payload, cx);
                        });
                    }
                }),
        );
        for pct in [75u16, 100, 125, 150, 175, 200] {
            scale_group = scale_group.child(
                SpActionButton::new(SharedString::from(format!("set-popup-scale-{pct}")))
                    .label(format!("{pct}%"))
                    .small()
                    .selected(cur_popup_scale == pct)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.config.popup_scale_percent = pct;
                                this.commit_config(cx);
                                let payload = this.sample_toast_payload(false);
                                this.show_connection_popup(payload, cx);
                            });
                        }
                    }),
            );
        }
        scale_group = scale_group.child(
            SpActionButton::new("set-popup-scale-inc")
                .label("+")
                .small()
                .on_click({
                    let view = view_weak.clone();
                    move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            let cur = this.config.popup_scale_percent.clamp(50, 200);
                            this.config.popup_scale_percent = (cur + 10).min(200);
                            this.commit_config(cx);
                            let payload = this.sample_toast_payload(false);
                            this.show_connection_popup(payload, cx);
                        });
                    }
                }),
        );

        let power_notif_card = SpSection::new("Notifications")
            .action(
                SpButton::new("set-test-popup", "Test popup")
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                if this.config.custom_popup_notifications {
                                    let payload =
                                        this.sample_toast_payload(this.config.popup_sound_enabled);
                                    this.show_connection_popup(payload, cx);
                                } else if let Some(tray) = &this.tray {
                                    let sample = this.sample_toast_payload(false);
                                    let model = if sample.is_edge {
                                        "DualSense Edge"
                                    } else {
                                        "DualSense"
                                    };
                                    let body = format_connected_notification_body(
                                        sample.transport,
                                        sample.battery_percent.unwrap_or(85),
                                        sample.battery_status,
                                    );
                                    tray.show_notification(
                                        format!("{model} Connected"),
                                        body,
                                        false,
                                    );
                                }
                            });
                        }
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        SpSettingRow::new(
                            "Desktop notifications",
                            SpSwitch::new("set-notif-all-sw", notif_on)
                                .emphasized(true)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.notifications_enabled = checked;
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description(
                            "Show notifications when controllers connect, disconnect, or run low",
                        ),
                    )
                    .child(
                        SpSettingRow::new(
                            "Custom popup notifications",
                            SpSwitch::new("set-notif-custom-sw", notif_on && custom_popup_on)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.custom_popup_notifications = checked;
                                            if checked {
                                                this.config.notifications_enabled = true;
                                            }
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description(platform_text::CUSTOM_POPUP_DESC),
                    )
                    .child(
                        SpSettingRow::new(
                            "Custom popup sound effect",
                            SpSwitch::new("set-notif-sound-sw", popup_sound_active).on_change({
                                let view = view_weak.clone();
                                move |checked, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.config.popup_sound_enabled = checked;
                                        this.commit_config(cx);
                                    });
                                }
                            }),
                        )
                        .description("Play the custom chime when the controller popup appears"),
                    )
                    .child(
                        SpSlider::new("set-popup-vol-slider", cur_popup_volume as f32 / 100.0)
                            .label("Popup chime volume")
                            .value_text(format!("{cur_popup_volume}%"))
                            .step(0.05)
                            .accent()
                            .dragging(popup_vol_dragging)
                            .disabled(!popup_sound_active)
                            .bounds_slot(
                                ActiveSlider::PopupVolume.slot(),
                                Rc::clone(&self.slider_bounds),
                            )
                            .on_mouse_down({
                                let view = view_weak.clone();
                                move |ev, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.start_slider_drag(
                                            ActiveSlider::PopupVolume,
                                            ev.position.x,
                                            cx,
                                        );
                                    });
                                }
                            })
                            .on_keyboard_change({
                                let view = view_weak.clone();
                                move |ratio, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.apply_slider_live(
                                            ActiveSlider::PopupVolume,
                                            ratio,
                                            cx,
                                        );
                                        this.commit_config(cx);
                                        if this.config.popup_sound_enabled
                                            && this.config.popup_volume_percent > 0
                                        {
                                            toast::play_notify_sound(
                                                this.config.popup_volume_percent,
                                            );
                                        }
                                    });
                                }
                            }),
                    )
                    .child(SpDivider::horizontal())
                    .child(
                        SpSettingRow::new("Custom popup size", scale_group)
                            .description(format!("Current scale: {cur_popup_scale}%")),
                    )
                    .child(SpDivider::horizontal())
                    .child(
                        SpSettingRow::new(
                            "Connect & disconnect alerts",
                            SpSwitch::new("set-notif-conn-sw", notif_on && notif_conn_on)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.notify_connect_disconnect = checked;
                                            if checked {
                                                this.config.notifications_enabled = true;
                                            }
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description("Notify when a DualSense connects or disconnects"),
                    )
                    .child(
                        SpSettingRow::new(
                            "Low battery alerts",
                            SpSwitch::new("set-notif-low-sw", notif_on && notif_low_on).on_change({
                                let view = view_weak.clone();
                                move |checked, _, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.config.notify_low_battery = checked;
                                        if checked {
                                            this.config.notifications_enabled = true;
                                        }
                                        this.commit_config(cx);
                                    });
                                }
                            }),
                        )
                        .description("Warn when battery drops to your low-battery threshold"),
                    ),
            );

        // --- Integrations tab ---
        let dsu_on = self.config.dsu_enabled;
        let dsx_on = self.config.dsx_udp_enabled;
        let dsu_status = self
            .engine
            .as_ref()
            .map(Engine::dsu_status)
            .unwrap_or_default();
        let dsx_status = self
            .engine
            .as_ref()
            .map(Engine::dsx_udp_status)
            .unwrap_or_default();

        let (dsu_tone, dsu_status_text) = if !dsu_on {
            (StatusTone::Neutral, "Off".to_owned())
        } else if let Some(err) = dsu_status.last_error.as_ref() {
            (StatusTone::Negative, err.clone())
        } else if dsu_status.running {
            (
                StatusTone::Positive,
                format!(
                    "Listening 127.0.0.1:{} · {} client{}",
                    dsu_status.port,
                    dsu_status.subscriber_count,
                    if dsu_status.subscriber_count == 1 {
                        ""
                    } else {
                        "s"
                    }
                ),
            )
        } else {
            (
                StatusTone::Informative,
                format!("Starting on :{}", self.config.dsu_port),
            )
        };

        let (dsx_tone, dsx_status_text) = if !dsx_on {
            (StatusTone::Neutral, "Off".to_owned())
        } else if let Some(err) = dsx_status.last_error.as_ref() {
            (StatusTone::Negative, err.clone())
        } else if dsx_status.running {
            let state_label = if dsx_status.override_active {
                "Mod override active"
            } else {
                "Waiting for mods"
            };
            (
                StatusTone::Positive,
                format!(
                    "Listening 127.0.0.1:{} · {state_label} ({} pkts)",
                    dsx_status.port, dsx_status.packets_received
                ),
            )
        } else {
            (
                StatusTone::Informative,
                format!("Starting on :{}", self.config.dsx_udp_port),
            )
        };

        let integrations_card = SpSection::new("Integrations (CemuHook & DSX Mods)")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        SpSettingRow::new(
                            "CemuHook / DSU server",
                            SpSwitch::new("set-dsu-sw", dsu_on)
                                .emphasized(true)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.dsu_enabled = checked;
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description(
                            "Stream calibrated gyro, accel & touchpad to emulators (Cemu, Dolphin, Ryujinx, RPCS3)",
                        ),
                    )
                    .child(SpStatusLight::new(dsu_status_text, dsu_tone))
                    .child(SpDivider::horizontal())
                    .child(
                        SpSettingRow::new(
                            "DSX UDP mod server",
                            SpSwitch::new("set-dsx-udp-sw", dsx_on)
                                .emphasized(true)
                                .on_change({
                                    let view = view_weak.clone();
                                    move |checked, _, cx| {
                                        let _ = view.update(cx, |this, cx| {
                                            this.config.dsx_udp_enabled = checked;
                                            this.commit_config(cx);
                                        });
                                    }
                                }),
                        )
                        .description(
                            "Listen on DSX's UDP port (6969) so game mods can drive adaptive triggers & LEDs",
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(SpStatusLight::new(dsx_status_text, dsx_tone))
                            .when(dsx_on && dsx_status.override_active, |d| {
                                d.child(
                                    SpButton::new("set-dsx-reset", "Reset mod override")
                                        .secondary()
                                        .small()
                                        .on_click({
                                            let view = view_weak.clone();
                                            move |_, cx| {
                                                let _ = view.update(cx, |this, cx| {
                                                    if let Some(engine) = &this.engine {
                                                        engine.clear_dsx_override();
                                                    }
                                                    this.set_status_notice(
                                                        "Cleared DSX mod override",
                                                        Some(NOTICE_TTL),
                                                    );
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                )
                            }),
                    ),
            );

        let selected_tab_idx = SettingsTab::ALL
            .iter()
            .position(|&t| t == self.settings_tab)
            .unwrap_or(0);
        let tab_items: Vec<SpTabItem> = SettingsTab::ALL
            .iter()
            .map(|&t| {
                SpTabItem::new(t.label()).attention(t == SettingsTab::Drivers && !all_drivers_ok)
            })
            .collect();

        let tabs = SpTabs::new("settings-tabs", tab_items)
            .selected(selected_tab_idx)
            .on_select({
                let view = view_weak.clone();
                move |idx, _, cx| {
                    if let Some(&tab) = SettingsTab::ALL.get(idx) {
                        let _ = view.update(cx, |this, cx| {
                            this.settings_tab = tab;
                            cx.notify();
                        });
                    }
                }
            });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(page_header(
                "Settings",
                platform_text::SETTINGS_SUBTITLE,
                &theme,
            ))
            .child(tabs)
            .child({
                let tab_idx = self.settings_tab as usize;
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .children(match self.settings_tab {
                        SettingsTab::General => vec![
                            self.card_enter_tab(appearance_card, tab_idx, 0, cx),
                            self.card_enter_tab(startup_card, tab_idx, 1, cx),
                            self.card_enter_tab(power_notif_card, tab_idx, 2, cx),
                        ],
                        SettingsTab::Drivers => {
                            vec![self.card_enter_tab(drivers_card, tab_idx, 0, cx)]
                        }
                        SettingsTab::Integrations => {
                            vec![self.card_enter_tab(integrations_card, tab_idx, 0, cx)]
                        }
                        SettingsTab::Updates => vec![
                            self.card_enter_tab(updates_card, tab_idx, 0, cx),
                            self.card_enter_tab(config_card, tab_idx, 1, cx),
                        ],
                    })
            })
    }
}
