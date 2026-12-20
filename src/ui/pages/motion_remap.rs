use std::rc::Rc;

use gpui::{Context, Div, FontWeight, SharedString, div, prelude::*, px};

use crate::emu::EmulationMode;
use crate::engine::keyboard::send_combo_tap;
use crate::engine::profile::{
    ButtonAction, GyroAimMode, GyroOutputMode, MAX_MACRO_STEPS, MOD_ALT, MOD_CTRL, MOD_SHIFT,
    MediaKey, RemappableButton, format_key_combo,
};
use crate::ui::platform_text;
use crate::ui::remap_diagram::{RemapDiagramProps, RemapSelectHandler, render_remap_diagram};
use crate::ui::spectrum::motion::{BASE_MS, enter_slide, pulse_while};
use crate::ui::spectrum::{
    MotionPrefs, SpActionButton, SpActionGroup, SpButton, SpDivider, SpInlineAlert, SpPicker,
    SpSection, SpSegmentedControl, SpSettingRow, SpStatusLight, SpSwitch, SpTabItem, SpTabs,
    StatusTone,
};
use crate::ui::theme::{FONT_MONO, Theme, color, metrics};
use crate::ui::widgets::text_tooltip;
use crate::ui::{
    ActiveSlider, DsMasterView, HotkeyRecordTarget, MAX_GYRO_DZ, MotionRemapTab, SENSITIVITY_STEPS,
};

use super::page_header;

impl DsMasterView {
    /// Page: Motion & button remap (split into `Gyro & Touchpad` and `Button Remap` tabs).
    pub(crate) fn render_motion_remap_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());

        let custom_count = profile.button_map.custom_count() + profile.action_map.custom_count();
        let remap_tab_label = if custom_count > 0 {
            format!("Button Remap ({custom_count})")
        } else {
            "Button Remap".to_owned()
        };

        let tab_idx = match self.motion_tab {
            MotionRemapTab::GyroTouchpad => 0,
            MotionRemapTab::ButtonRemap => 1,
        };
        let tabs = SpTabs::new(
            "mr-sub-tabs",
            vec![
                SpTabItem::new("Gyro & Touchpad"),
                SpTabItem::new(remap_tab_label),
            ],
        )
        .selected(tab_idx)
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                let next = if idx == 1 {
                    MotionRemapTab::ButtonRemap
                } else {
                    MotionRemapTab::GyroTouchpad
                };
                let _ = view.update(cx, |this, cx| {
                    if this.motion_tab != next {
                        this.motion_tab = next;
                        this.recording_hotkey = None;
                        this.capturing_turbo_button = None;
                        cx.notify();
                    }
                });
            }
        });

        let body = match self.motion_tab {
            MotionRemapTab::GyroTouchpad => self.render_gyro_touchpad_tab(cx),
            MotionRemapTab::ButtonRemap => self.render_button_remap_tab(cx),
        };

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(page_header(
                        "Motion & button remap",
                        "Tune gyro aiming, touchpad mouse, Flick Stick, button remapping, macros, and turbo",
                        &theme,
                    ))
                    .when(self.motion_tab == MotionRemapTab::GyroTouchpad, |d| {
                        d.child(self.render_raw_output_toggle(cx))
                    }),
            )
            .child(tabs)
            .child(body)
    }

    fn render_gyro_touchpad_tab(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let snap = self.selected_snapshot().copied().unwrap_or_default();

        // Left column: Gyro aiming & IMU
        let gyro_enabled = profile.gyro_mode != GyroAimMode::Off;
        let gyro_mode_idx = GyroAimMode::ALL
            .iter()
            .position(|&m| m == profile.gyro_mode)
            .unwrap_or(0);
        let gyro_mode_picker = SpPicker::new(
            "mr-gyro-mode-picker",
            GyroAimMode::ALL.iter().map(|m| m.label()).collect(),
        )
        .selected(gyro_mode_idx)
        .min_w(px(164.0))
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&mode) = GyroAimMode::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config.settings_mut_for(this.edit_mac()).gyro_mode = mode;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let gyro_out_idx = GyroOutputMode::ALL
            .iter()
            .position(|&m| m == profile.gyro_output)
            .unwrap_or(0);
        let gyro_out_seg = SpSegmentedControl::new(
            "mr-gyro-out-seg",
            GyroOutputMode::ALL.iter().map(|m| m.label()).collect(),
        )
        .selected(gyro_out_idx)
        .disabled(!gyro_enabled)
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&mode) = GyroOutputMode::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config.settings_mut_for(this.edit_mac()).gyro_output = mode;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let gyro_sens_idx = SENSITIVITY_STEPS
            .iter()
            .position(|&(_, s)| (profile.gyro_sensitivity - s).abs() < 0.01)
            .unwrap_or(1);
        let gyro_sens_seg = SpSegmentedControl::new(
            "mr-gyro-sens-seg",
            SENSITIVITY_STEPS.iter().map(|&(lbl, _)| lbl).collect(),
        )
        .selected(gyro_sens_idx)
        .disabled(!gyro_enabled)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&(_, sens)) = SENSITIVITY_STEPS.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        if s.gyro_mode == GyroAimMode::Off {
                            s.gyro_mode = GyroAimMode::HoldL2;
                        }
                        s.gyro_sensitivity = sens;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let gyro_dz_slider = self.render_sp_slider(
            "mr-gyro-dz-slider",
            "Gyro deadzone",
            format!("{:.1}°/s", profile.gyro_deadzone),
            (profile.gyro_deadzone / MAX_GYRO_DZ).clamp(0.0, 1.0),
            0.2 / MAX_GYRO_DZ,
            true,
            !gyro_enabled,
            ActiveSlider::GyroDeadzone,
            cx,
        );

        let gyro_axes_group = SpActionGroup::new()
            .child(
                SpActionButton::new("mr-gy-yaw")
                    .label("Yaw")
                    .selected(profile.gyro_use_yaw)
                    .disabled(!gyro_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.gyro_use_yaw = !s.gyro_use_yaw;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-gy-roll")
                    .label("Roll")
                    .selected(profile.gyro_use_roll)
                    .disabled(!gyro_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.gyro_use_roll = !s.gyro_use_roll;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-gy-invx")
                    .label("Invert X")
                    .selected(profile.gyro_invert_x)
                    .disabled(!gyro_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.gyro_invert_x = !s.gyro_invert_x;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-gy-invy")
                    .label("Invert Y")
                    .selected(profile.gyro_invert_y)
                    .disabled(!gyro_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.gyro_invert_y = !s.gyro_invert_y;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let imu_readout = div()
            .px_3()
            .py_2()
            .rounded(metrics::RADIUS_SM)
            .bg(color(theme.bg_control))
            .border_1()
            .border_color(color(theme.border_divider))
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .font_family(FONT_MONO)
                    .text_color(color(theme.text_secondary))
                    .child(format!(
                        "Gyro   P {:+.1} · Y {:+.1} · R {:+.1} °/s",
                        snap.gyro_dps[0], snap.gyro_dps[1], snap.gyro_dps[2]
                    )),
            )
            .child(
                div()
                    .text_xs()
                    .font_family(FONT_MONO)
                    .text_color(color(theme.text_muted))
                    .child(format!(
                        "Accel  X {:+.2} · Y {:+.2} · Z {:+.2} g",
                        snap.accel_g[0], snap.accel_g[1], snap.accel_g[2]
                    )),
            );

        let gyro_card = SpSection::new("Gyro aiming & IMU")
            .action(SpStatusLight::new(
                if gyro_enabled {
                    profile.gyro_mode.label()
                } else {
                    "Off"
                },
                if gyro_enabled {
                    StatusTone::Positive
                } else {
                    StatusTone::Neutral
                },
            ))
            .child(
                SpSettingRow::new("Activation mode", gyro_mode_picker)
                    .description("Choose when controller motion drives aim"),
            )
            .child(
                SpSettingRow::new("Map gyro to", gyro_out_seg)
                    .description("Route gyro deltas to desktop mouse or virtual right stick"),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(if gyro_enabled {
                                theme.text_secondary
                            } else {
                                theme.text_muted
                            }))
                            .child("Gyro sensitivity"),
                    )
                    .child(gyro_sens_seg),
            )
            .child(gyro_dz_slider)
            .child(
                SpSettingRow::new("Axes & inversion", gyro_axes_group)
                    .description("Select yaw/roll steering axes and optional inversion"),
            )
            .child(SpDivider::horizontal())
            .child(imu_readout);

        // Right column card 1: Touchpad mouse
        let tp_enabled = profile.touchpad_mouse;
        let tp_sens_idx = SENSITIVITY_STEPS
            .iter()
            .position(|&(_, s)| (profile.touchpad_sensitivity - s).abs() < 0.01)
            .unwrap_or(1);
        let tp_sens_seg = SpSegmentedControl::new(
            "mr-tp-sens-seg",
            SENSITIVITY_STEPS.iter().map(|&(lbl, _)| lbl).collect(),
        )
        .selected(tp_sens_idx)
        .disabled(!tp_enabled)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&(_, sens)) = SENSITIVITY_STEPS.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.touchpad_mouse = true;
                        s.touchpad_sensitivity = sens;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let tp_gestures = SpActionGroup::new()
            .child(
                SpActionButton::new("mr-tp-scroll")
                    .label("2-finger scroll")
                    .selected(profile.touchpad_scroll)
                    .disabled(!tp_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.touchpad_scroll = !s.touchpad_scroll;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-tp-tap")
                    .label("Tap to click")
                    .selected(profile.touchpad_tap_to_click)
                    .disabled(!tp_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.touchpad_tap_to_click = !s.touchpad_tap_to_click;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-tp-split")
                    .label("Split L/R click")
                    .selected(profile.touchpad_split_click)
                    .disabled(!tp_enabled)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.touchpad_split_click = !s.touchpad_split_click;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let touchpad_card = SpSection::new("Touchpad mouse")
            .action(
                SpSwitch::new("mr-tp-sw", tp_enabled)
                    .emphasized(true)
                    .on_change({
                        let view = view_weak.clone();
                        move |checked, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .touchpad_mouse = checked;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(color(theme.text_muted))
                    .child("Use the DualSense touchpad as a precision desktop trackpad"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(if tp_enabled {
                                theme.text_secondary
                            } else {
                                theme.text_muted
                            }))
                            .child("Pointer sensitivity"),
                    )
                    .child(tp_sens_seg),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(if tp_enabled {
                                theme.text_secondary
                            } else {
                                theme.text_muted
                            }))
                            .child("Gestures"),
                    )
                    .child(tp_gestures),
            );

        // Right column card 2: Flick Stick
        let fs_on = profile.flick_stick_enabled;
        let fs_turn_presets: [(&str, f32); 5] = [
            ("2k", 2000.0),
            ("4k", 4000.0),
            ("8k", 8000.0),
            ("12k", 12000.0),
            ("16k", 16000.0),
        ];
        let mut fs_turn_group = SpActionGroup::new();
        for (label, ppt) in fs_turn_presets {
            let active = fs_on && (profile.flick_stick_pixels_per_turn - ppt).abs() < 100.0;
            fs_turn_group = fs_turn_group.child(
                SpActionButton::new(SharedString::from(format!("mr-fs-ppt-{}", ppt as u32)))
                    .label(label)
                    .selected(active)
                    .disabled(!fs_on)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.flick_stick_enabled = true;
                                s.flick_stick_pixels_per_turn = ppt;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        let fs_nudge = SpActionGroup::new()
            .child(
                SpActionButton::new("mr-fs-dec")
                    .label("-500")
                    .disabled(!fs_on)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.flick_stick_pixels_per_turn =
                                    (s.flick_stick_pixels_per_turn - 500.0).max(200.0);
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("mr-fs-inc")
                    .label("+500")
                    .disabled(!fs_on)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.flick_stick_pixels_per_turn =
                                    (s.flick_stick_pixels_per_turn + 500.0).min(40_000.0);
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let fs_speed_opts: [(&str, u16); 3] = [
            ("Snappy (40ms)", 40),
            ("Fast (80ms)", 80),
            ("Smooth (130ms)", 130),
        ];
        let fs_speed_idx = fs_speed_opts
            .iter()
            .position(|&(_, ms)| profile.flick_stick_flick_ms == ms)
            .unwrap_or(1);
        let fs_speed_seg = SpSegmentedControl::new(
            "mr-fs-speed-seg",
            fs_speed_opts.iter().map(|&(lbl, _)| lbl).collect(),
        )
        .selected(fs_speed_idx)
        .disabled(!fs_on)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&(_, ms)) = fs_speed_opts.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.flick_stick_enabled = true;
                        s.flick_stick_flick_ms = ms;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let fs_thresh_opts: [(&str, f32); 3] = [("65%", 0.65), ("80%", 0.80), ("90%", 0.90)];
        let fs_thresh_idx = fs_thresh_opts
            .iter()
            .position(|&(_, th)| (profile.flick_stick_threshold - th).abs() < 0.02)
            .unwrap_or(1);
        let fs_thresh_seg = SpSegmentedControl::new(
            "mr-fs-thresh-seg",
            fs_thresh_opts.iter().map(|&(lbl, _)| lbl).collect(),
        )
        .selected(fs_thresh_idx)
        .disabled(!fs_on)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&(_, th)) = fs_thresh_opts.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.flick_stick_enabled = true;
                        s.flick_stick_threshold = th;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let mut flick_card = SpSection::new("Flick Stick (right stick)")
            .action(
                SpSwitch::new("mr-fs-sw", fs_on)
                    .emphasized(true)
                    .on_change({
                        let view = view_weak.clone();
                        move |checked, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .flick_stick_enabled = checked;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(color(theme.text_muted))
                    .child("Snap-turn camera to stick angle & sweep smoothly via mouse (centers virtual R-stick)"),
            );

        if fs_on
            && (profile.gyro_output != GyroOutputMode::Mouse
                || profile.gyro_mode == GyroAimMode::Off)
        {
            let warn_msg = if profile.gyro_output != GyroOutputMode::Mouse {
                "Gyro is not mapped to Mouse — Flick Stick only turns horizontally; map gyro to Mouse for vertical aiming."
            } else {
                "Gyro aim is Off — Flick Stick only turns horizontally; enable Gyro (Always On) for vertical aiming."
            };
            flick_card = flick_card.child(SpInlineAlert::new(warn_msg, StatusTone::Notice));
        }

        flick_card = flick_card
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(color(if fs_on {
                                        theme.text_secondary
                                    } else {
                                        theme.text_muted
                                    }))
                                    .child("360° turn counts"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(FONT_MONO)
                                    .text_color(color(theme.text_secondary))
                                    .child(format!(
                                        "{} px",
                                        profile.flick_stick_pixels_per_turn.round() as u32
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(fs_turn_group)
                            .child(fs_nudge),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(if fs_on {
                                theme.text_secondary
                            } else {
                                theme.text_muted
                            }))
                            .child("Flick speed"),
                    )
                    .child(fs_speed_seg),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(if fs_on {
                                theme.text_secondary
                            } else {
                                theme.text_muted
                            }))
                            .child("Engage threshold"),
                    )
                    .child(fs_thresh_seg),
            );

        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap_4()
            .child(
                div()
                    .flex_1()
                    .min_w(px(360.0))
                    .child(self.card_enter_tab(gyro_card, 0, 0, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(360.0))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.card_enter_tab(touchpad_card, 0, 1, cx))
                    .child(self.card_enter_tab(flick_card, 0, 2, cx)),
            )
    }

    fn render_button_remap_tab(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let snap = self.selected_snapshot().copied().unwrap_or_default();

        let custom_count = profile.button_map.custom_count() + profile.action_map.custom_count();
        let has_edge_custom = RemappableButton::SOURCES.iter().any(|&src| {
            src.is_edge_only()
                && (profile.button_map.get(src) != src || !profile.action_map.get(src).is_none())
        });
        let show_edge = snap.is_edge || has_edge_custom;

        // 1. Hero Interactive DualSense Remap Diagram card
        let active_src = self.selected_remap_src.unwrap_or(RemappableButton::Cross);
        let on_diagram_select: RemapSelectHandler = {
            let view = view_weak.clone();
            Rc::new(move |btn, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.recording_hotkey = None;
                    this.selected_remap_src = Some(btn);
                    cx.notify();
                });
            })
        };

        let diagram = render_remap_diagram(
            RemapDiagramProps {
                selected: Some(active_src),
                button_map: &profile.button_map,
                action_map: &profile.action_map,
                mic_controls_sys: profile.mic_button_controls_windows_mic,
                snap,
                show_edge,
                on_select: on_diagram_select,
            },
            &theme,
        );

        let diagram_header_action = div()
            .flex()
            .items_center()
            .gap_3()
            .child(SpStatusLight::new(
                if custom_count == 0 {
                    "1:1 default".to_owned()
                } else {
                    format!("{custom_count} customized")
                },
                if custom_count == 0 {
                    StatusTone::Neutral
                } else {
                    StatusTone::Informative
                },
            ))
            .child(
                SpActionButton::new("mr-map-reset-all")
                    .label("Reset all")
                    .small()
                    .disabled(custom_count == 0)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.button_map = Default::default();
                                s.action_map = Default::default();
                                this.recording_hotkey = None;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let diagram_card = SpSection::new("Interactive DualSense remap")
            .action(diagram_header_action)
            .child(diagram)
            .child(
                div()
                    .text_xs()
                    .text_color(color(theme.text_muted))
                    .child("Click any callout or physical button on the DualSense to edit its gamepad output, hotkey, media key, or macro. Live presses highlight in green."),
            );

        // 2. Binding Inspector card (always anchored to the active button so layout never jumps)
        let reduced = MotionPrefs::reduced(cx);
        let inspector_card = enter_slide(
            div()
                .w_full()
                .flex_shrink_0()
                .child(self.render_binding_inspector(active_src, show_edge, cx)),
            (
                "mr-insp-in",
                self.page_enter_gen
                    .wrapping_mul(32)
                    .wrapping_add(active_src as usize),
            ),
            BASE_MS,
            -4.0,
            reduced,
        );

        // 3. Turbo rapid-fire card (using SpPicker instead of manual root overlay)
        let turbo_targets: &[RemappableButton] = &RemappableButton::TURBO_TARGETS;
        let turbo_target_idx = turbo_targets
            .iter()
            .position(|&b| b == profile.turbo.target)
            .unwrap_or(0);
        let turbo_picker = SpPicker::new(
            "mr-turbo-target-picker",
            turbo_targets.iter().map(|b| b.label()).collect(),
        )
        .selected(turbo_target_idx)
        .min_w(px(156.0))
        .open_upward(true)
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&target) = RemappableButton::TURBO_TARGETS.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.capturing_turbo_button = None;
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.turbo.target = target;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let turbo_capturing = self.capturing_turbo_button.is_some();
        let turbo_listen_btn = pulse_while(
            div().flex_shrink_0().child(
                SpActionButton::new("mr-tb-listen")
                    .label(if turbo_capturing {
                        "Press a button…"
                    } else {
                        "Press to select"
                    })
                    .selected(turbo_capturing)
                    .disabled(!snap.active && !turbo_capturing)
                    .tooltip(text_tooltip(if turbo_capturing {
                        "Press a button on your controller, or click / press Esc to cancel"
                    } else if snap.active {
                        "Press the button you want on your controller"
                    } else {
                        "Connect a controller to select a button by pressing it"
                    }))
                    .on_click({
                        let view = view_weak.clone();
                        move |window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.toggle_turbo_button_capture(window, cx);
                            });
                        }
                    }),
            ),
            "mr-tb-pulse",
            turbo_capturing,
            reduced,
        );

        let rate_opts: [u8; 4] = [5, 10, 15, 20];
        let rate_idx = rate_opts
            .iter()
            .position(|&r| r == profile.turbo.rate_hz)
            .unwrap_or(1);
        let rate_seg = SpSegmentedControl::new("mr-turbo-rate-seg", vec!["5 Hz", "10 Hz", "15 Hz", "20 Hz"])
            .selected(rate_idx)
            .on_select({
                let view = view_weak.clone();
                move |idx, _, cx| {
                    if let Some(&rate) = rate_opts.get(idx) {
                        let _ = view.update(cx, |this, cx| {
                            let s = this.config.settings_mut_for(this.edit_mac());
                            s.turbo.enabled = true;
                            s.turbo.rate_hz = rate;
                            this.commit_config(cx);
                        });
                    }
                }
            });

        let mut turbo_card = SpSection::new("Turbo & hardware")
            .action(
                SpSwitch::new("mr-turbo-sw", profile.turbo.enabled)
                    .label("Turbo")
                    .emphasized(true)
                    .on_change({
                        let view = view_weak.clone();
                        move |checked, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .turbo
                                    .enabled = checked;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(
                SpSettingRow::new(
                    "Target button",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(turbo_picker)
                        .child(turbo_listen_btn),
                )
                .description("Pulse the selected button at a fixed rate while held"),
            )
            .child(SpDivider::horizontal())
            .child(
                SpSettingRow::new("Pulse rate", rate_seg)
                    .description("Repetition frequency sent to the virtual controller"),
            )
            .child(SpDivider::horizontal())
            .child(
                SpSettingRow::new(
                    platform_text::SYS_MIC_TOGGLE_TITLE,
                    SpSwitch::new("mr-win-mic-sw", profile.mic_button_controls_windows_mic)
                        .emphasized(true)
                        .on_change({
                            let view = view_weak.clone();
                            move |checked, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    let s = this.config.settings_mut_for(this.edit_mac());
                                    s.mic_button_controls_windows_mic = checked;
                                    if checked
                                        && matches!(
                                            this.recording_hotkey,
                                            Some(
                                                HotkeyRecordTarget::SingleKey(
                                                    RemappableButton::MicMute
                                                ) | HotkeyRecordTarget::MacroStep(
                                                    RemappableButton::MicMute
                                                )
                                            )
                                        )
                                    {
                                        this.recording_hotkey = None;
                                    }
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description(platform_text::SYS_MIC_TOGGLE_DESC),
            );

        if profile.turbo.enabled && profile.emulation == EmulationMode::None {
            turbo_card = turbo_card.child(SpInlineAlert::new(
                "Enable Xbox 360, DualShock 4, or DualSense emulation for games to receive Turbo pulses.",
                StatusTone::Notice,
            ));
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.card_enter_tab(diagram_card, 1, 0, cx))
            .child(inspector_card)
            .child(self.card_enter_tab(turbo_card, 1, 2, cx))
    }

    fn render_binding_inspector(
        &self,
        src: RemappableButton,
        show_edge: bool,
        cx: &mut Context<Self>,
    ) -> SpSection {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let cur_dst = profile.button_map.get(src);
        let cur_act = profile.action_map.get(src);

        let mut header_actions = div().flex().items_center().gap_2();
        if cur_dst != src || !cur_act.is_none() {
            header_actions = header_actions.child(
                SpActionButton::new("mr-dst-reset-one")
                    .label("Reset button")
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.button_map.set(src, src);
                                s.action_map.set(src, ButtonAction::None);
                                this.recording_hotkey = None;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }
        if cur_dst != src && cur_dst != RemappableButton::None {
            header_actions = header_actions.child(
                SpActionButton::new("mr-dst-swap")
                    .label(format!("Swap with {}", cur_dst.label()))
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let map =
                                    &mut this.config.settings_mut_for(this.edit_mac()).button_map;
                                map.set(src, src);
                                map.swap(src, cur_dst);
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        let title = format!("Binding inspector — {}", src.label());

        if src == RemappableButton::MicMute && profile.mic_button_controls_windows_mic {
            return SpSection::new(title)
                .action(header_actions)
                .child(SpInlineAlert::new(
                    platform_text::SYS_MIC_LOCKED_INFO,
                    StatusTone::Informative,
                ));
        }

        // Gamepad output picker (Off + visible sources)
        let mut dst_options: Vec<RemappableButton> = Vec::with_capacity(23);
        dst_options.push(RemappableButton::None);
        for dst in RemappableButton::SOURCES {
            if dst.is_edge_only() && !show_edge && cur_dst != dst {
                continue;
            }
            dst_options.push(dst);
        }
        let dst_labels: Vec<&'static str> = dst_options
            .iter()
            .map(|&b| {
                if b == RemappableButton::None {
                    "Disabled (Off)"
                } else {
                    b.label()
                }
            })
            .collect();
        let dst_idx = dst_options.iter().position(|&b| b == cur_dst).unwrap_or(0);

        let dst_picker = SpPicker::new(
            SharedString::from(format!("mr-dst-picker-{}", src.label())),
            dst_labels,
        )
        .selected(dst_idx)
        .min_w(px(184.0))
        .on_select({
            let view = view_weak.clone();
            let opts = dst_options.clone();
            move |idx, _, cx| {
                if let Some(&dst) = opts.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config
                            .settings_mut_for(this.edit_mac())
                            .button_map
                            .set(src, dst);
                        this.commit_config(cx);
                    });
                }
            }
        });

        // Keyboard / Media / Macro controls
        let reduced = MotionPrefs::reduced(cx);
        let recording_single = self.recording_hotkey == Some(HotkeyRecordTarget::SingleKey(src));
        let recording_macro = self.recording_hotkey == Some(HotkeyRecordTarget::MacroStep(src));

        let mut hotkey_bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(pulse_while(
                div().flex_shrink_0().child(
                    SpButton::new(
                        "mr-act-rec",
                        if recording_single {
                            platform_text::HOTKEY_RECORD_PROMPT
                        } else {
                            "Record hotkey"
                        },
                    )
                    .accent()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.toggle_hotkey_recording(
                                    HotkeyRecordTarget::SingleKey(src),
                                    window,
                                    cx,
                                );
                            });
                        }
                    }),
                ),
                "mr-rec-pulse",
                recording_single,
                reduced,
            ));

        if let ButtonAction::Key {
            vk,
            modifiers,
            hold,
        } = cur_act
        {
            hotkey_bar = hotkey_bar
                .child(
                    SpActionButton::new("mr-act-hold")
                        .label(if hold { "Mode: Hold" } else { "Mode: Tap" })
                        .selected(hold)
                        .on_click({
                            let view = view_weak.clone();
                            move |_, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.config.settings_mut_for(this.edit_mac()).action_map.set(
                                        src,
                                        ButtonAction::Key {
                                            vk,
                                            modifiers,
                                            hold: !hold,
                                        },
                                    );
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .child(
                    SpActionButton::new("mr-act-test")
                        .label("Test")
                        .on_click(move |_, _| {
                            send_combo_tap(vk, modifiers);
                        }),
                );
        }

        if !cur_act.is_none() {
            hotkey_bar = hotkey_bar.child(
                SpActionButton::new("mr-act-clear")
                    .label("Clear action")
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .action_map
                                    .set(src, ButtonAction::None);
                                this.recording_hotkey = None;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        let quick_hotkeys: [(&str, u16, u8); 16] = [
            ("Ctrl+Shift+M", 0x4D, MOD_CTRL | MOD_SHIFT),
            ("Ctrl+Shift+D", 0x44, MOD_CTRL | MOD_SHIFT),
            ("F13", 0x7C, 0),
            ("F14", 0x7D, 0),
            ("F15", 0x7E, 0),
            ("F16", 0x7F, 0),
            ("PrintScr", 0x2C, 0),
            ("Alt+F10", 0x79, MOD_ALT),
            ("LAlt", 0xA4, 0),
            ("RAlt", 0xA5, 0),
            ("LCtrl", 0xA2, 0),
            ("RCtrl", 0xA3, 0),
            ("LShift", 0xA0, 0),
            ("RShift", 0xA1, 0),
            (platform_text::QUICK_KEY_LEFT_META, 0x5B, 0),
            (platform_text::QUICK_KEY_RIGHT_META, 0x5C, 0),
        ];
        let mut quick_hk_row = div().flex().flex_wrap().gap(px(6.0));
        for (label, vk, mods) in quick_hotkeys {
            let active = matches!(
                cur_act,
                ButtonAction::Key {
                    vk: cvk,
                    modifiers: cm,
                    ..
                } if cvk == vk && cm == mods
            );
            quick_hk_row = quick_hk_row.child(
                SpActionButton::new(SharedString::from(format!("mr-qhk-{label}")))
                    .label(label)
                    .selected(active)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.recording_hotkey = None;
                                this.config.settings_mut_for(this.edit_mac()).action_map.set(
                                    src,
                                    ButtonAction::Key {
                                        vk,
                                        modifiers: mods,
                                        hold: false,
                                    },
                                );
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        let mut media_row = div().flex().flex_wrap().gap(px(6.0));
        for mk in MediaKey::ALL {
            let active = cur_act == ButtonAction::Media(mk);
            media_row = media_row.child(
                SpActionButton::new(SharedString::from(format!("mr-mk-{}", mk.label())))
                    .label(mk.label())
                    .selected(active)
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.recording_hotkey = None;
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .action_map
                                    .set(src, ButtonAction::Media(mk));
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        let macro_summary = match cur_act {
            ButtonAction::Macro { steps, len } if len > 0 => {
                let parts: Vec<String> = steps
                    .iter()
                    .take((len as usize).min(MAX_MACRO_STEPS))
                    .map(|st| {
                        format!(
                            "{} ({}ms)",
                            format_key_combo(st.vk, st.modifiers),
                            st.delay_ms
                        )
                    })
                    .collect();
                parts.join(" → ")
            }
            _ => "No macro steps — click + Record step to chain keys".to_owned(),
        };

        let delay_opts: [u16; 4] = [25, 50, 100, 250];
        let delay_idx = delay_opts
            .iter()
            .position(|&ms| ms == self.macro_step_delay_ms)
            .unwrap_or(1);
        let delay_seg =
            SpSegmentedControl::new("mr-macro-delay-seg", vec!["25ms", "50ms", "100ms", "250ms"])
                .selected(delay_idx)
                .on_select({
                    let view = view_weak.clone();
                    move |idx, _, cx| {
                        if let Some(&ms) = delay_opts.get(idx) {
                            let _ = view.update(cx, |this, cx| {
                                this.macro_step_delay_ms = ms;
                                cx.notify();
                            });
                        }
                    }
                });

        let mut macro_controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(pulse_while(
                div().flex_shrink_0().child(
                    SpButton::new(
                        "mr-macro-add",
                        if recording_macro {
                            platform_text::MACRO_STEP_RECORD_PROMPT
                        } else {
                            "+ Record step"
                        },
                    )
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |window, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.toggle_hotkey_recording(
                                    HotkeyRecordTarget::MacroStep(src),
                                    window,
                                    cx,
                                );
                            });
                        }
                    }),
                ),
                "mr-macro-pulse",
                recording_macro,
                reduced,
            ))
            .child(delay_seg);

        if let ButtonAction::Macro { steps, len } = cur_act
            && len > 0
        {
            macro_controls = macro_controls.child(
                SpActionButton::new("mr-macro-pop")
                    .label("Undo step")
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let new_len = len.saturating_sub(1);
                                let next = if new_len == 0 {
                                    ButtonAction::None
                                } else {
                                    ButtonAction::Macro {
                                        steps,
                                        len: new_len,
                                    }
                                };
                                this.config
                                    .settings_mut_for(this.edit_mac())
                                    .action_map
                                    .set(src, next);
                                this.commit_config(cx);
                            });
                        }
                    }),
            );
        }

        SpSection::new(title)
            .action(header_actions)
            .child(
                SpSettingRow::new("Gamepad output", dst_picker).description(if cur_dst == src {
                    "Passes through as its native button".to_owned()
                } else if cur_dst == RemappableButton::None {
                    "Disabled on the virtual controller".to_owned()
                } else {
                    format!("Remapped to {}", cur_dst.label())
                }),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(color(theme.text_primary))
                                    .child("Keyboard, media & macro action"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(FONT_MONO)
                                    .text_color(color(if cur_act.is_none() {
                                        theme.text_muted
                                    } else {
                                        theme.accent_default
                                    }))
                                    .child(cur_act.format_label()),
                            ),
                    )
                    .child(hotkey_bar)
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(theme.text_muted))
                            .pt_1()
                            .child("Quick hotkeys (Discord mute/deafen, F13–F16, capture, modifiers)"),
                    )
                    .child(quick_hk_row)
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(theme.text_muted))
                            .pt_1()
                            .child("Media keys"),
                    )
                    .child(media_row),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(theme.text_secondary))
                            .child("Macro sequence"),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded(metrics::RADIUS_SM)
                            .bg(color(theme.bg_control))
                            .border_1()
                            .border_color(color(theme.border_divider))
                            .text_xs()
                            .font_family(FONT_MONO)
                            .text_color(color(theme.text_secondary))
                            .child(macro_summary),
                    )
                    .child(macro_controls),
            )
    }
}
