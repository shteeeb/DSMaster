use gpui::{Context, Div, FontWeight, SharedString, div, prelude::*, px};

use crate::engine::profile::{CustomTriggerConfig, CustomTriggerMode, TriggerPreset};
use crate::i18n::{t, t_args};
use crate::ui::spectrum::motion::{BASE_MS, enter_slide};
use crate::ui::spectrum::{
    MotionPrefs, SpActionButton, SpActionGroup, SpDivider, SpPicker, SpSection,
    SpSegmentedControl, SpSettingRow, SpSwitch,
};
use crate::ui::theme::{Theme, color};
use crate::ui::widgets::{meter_row, trigger_travel_gauge};
use crate::ui::{
    ActiveSlider, DsMasterView, HAIR_TRIGGER_STEPS, MAX_TRIGGER_DZ_PCT, trigger_preset_desc,
};

impl DsMasterView {
    /// Page: Triggers & haptics
    pub(crate) fn render_triggers_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let snap = self.selected_snapshot().copied().unwrap_or_default();

        let l2_preset_lbl = if profile.override_triggers {
            profile.left_trigger_preset.label()
        } else {
            t("triggers-native-label")
        };
        let r2_preset_lbl = if profile.override_triggers {
            profile.right_trigger_preset.label()
        } else {
            t("triggers-native-label")
        };

        let left_trig_tuning = profile.left_trigger_tuning();
        let right_trig_tuning = profile.right_trigger_tuning();

        let travel_card = SpSection::new(t("triggers-travel-card")).child(
            div()
                .flex()
                .items_center()
                .gap_6()
                .child(trigger_travel_gauge(
                    t("overview-l2-trigger"),
                    snap.l2_analog,
                    left_trig_tuning.deadzone,
                    left_trig_tuning.hair_trigger,
                    l2_preset_lbl,
                    profile.override_triggers,
                    &theme,
                ))
                .child(div().w(px(1.0)).h(px(56.0)).bg(color(theme.border_divider)))
                .child(trigger_travel_gauge(
                    t("overview-r2-trigger"),
                    snap.r2_analog,
                    right_trig_tuning.deadzone,
                    right_trig_tuning.hair_trigger,
                    r2_preset_lbl,
                    profile.override_triggers,
                    &theme,
                )),
        );

        let l2_preset_idx = TriggerPreset::ALL
            .iter()
            .position(|&p| p == profile.left_trigger_preset)
            .unwrap_or(0);
        let r2_preset_idx = TriggerPreset::ALL
            .iter()
            .position(|&p| p == profile.right_trigger_preset)
            .unwrap_or(0);

        let l2_desc = if profile.override_triggers {
            trigger_preset_desc(profile.left_trigger_preset)
        } else {
            t("triggers-native-l2-desc")
        };
        let r2_desc = if profile.override_triggers {
            trigger_preset_desc(profile.right_trigger_preset)
        } else {
            t("triggers-native-r2-desc")
        };

        let l2_picker = SpPicker::new(
            "tp-l2-preset-picker",
            TriggerPreset::ALL.iter().map(|p| p.label()).collect(),
        )
        .selected(l2_preset_idx)
        .min_w(px(184.0))
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&preset) = TriggerPreset::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.override_triggers = true;
                        s.left_trigger_preset = preset;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let r2_picker = SpPicker::new(
            "tp-r2-preset-picker",
            TriggerPreset::ALL.iter().map(|p| p.label()).collect(),
        )
        .selected(r2_preset_idx)
        .min_w(px(184.0))
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&preset) = TriggerPreset::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        let s = this.config.settings_mut_for(this.edit_mac());
                        s.override_triggers = true;
                        s.right_trigger_preset = preset;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let build_custom_block = |is_left: bool,
                                  cfg: CustomTriggerConfig,
                                  cx: &mut Context<Self>|
         -> Div {
            let side_tag = if is_left { "L2" } else { "R2" };
            let mode_idx = CustomTriggerMode::ALL
                .iter()
                .position(|&m| m == cfg.mode)
                .unwrap_or(0);
            let mode_seg = SpSegmentedControl::new(
                SharedString::from(format!("tp-cust-{side_tag}-mode")),
                CustomTriggerMode::ALL.iter().map(|m| m.label()).collect(),
            )
            .selected(mode_idx)
            .on_select({
                let view = view_weak.clone();
                move |idx, _, cx| {
                    if let Some(&mode) = CustomTriggerMode::ALL.get(idx) {
                        let _ = view.update(cx, |this, cx| {
                            let s = this.config.settings_mut_for(this.edit_mac());
                            s.override_triggers = true;
                            if is_left {
                                s.left_custom_trigger.mode = mode;
                            } else {
                                s.right_custom_trigger.mode = mode;
                            }
                            this.commit_config(cx);
                        });
                    }
                }
            });

            let (s_sl, e_sl, f_sl, fq_sl) = if is_left {
                (
                    ActiveSlider::CustomLeftStart,
                    ActiveSlider::CustomLeftEnd,
                    ActiveSlider::CustomLeftForce,
                    ActiveSlider::CustomLeftFreq,
                )
            } else {
                (
                    ActiveSlider::CustomRightStart,
                    ActiveSlider::CustomRightEnd,
                    ActiveSlider::CustomRightForce,
                    ActiveSlider::CustomRightFreq,
                )
            };

            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(SpDivider::horizontal())
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(theme.gray_900))
                        .child(t_args("triggers-custom-params", &[("side", side_tag.into())])),
                )
                .child(SpSettingRow::new(t("triggers-actuator-mode"), mode_seg))
                .child(self.render_sp_slider(
                    format!("tp-cust-{side_tag}-start"),
                    t("triggers-start-zone"),
                    format!("{}", cfg.start_position),
                    cfg.start_position as f32 / 8.0,
                    1.0 / 8.0,
                    true,
                    false,
                    s_sl,
                    cx,
                ))
                .child(self.render_sp_slider(
                    format!("tp-cust-{side_tag}-end"),
                    t("triggers-end-zone"),
                    format!("{}", cfg.end_position),
                    (cfg.end_position.saturating_sub(1)) as f32 / 8.0,
                    1.0 / 8.0,
                    true,
                    false,
                    e_sl,
                    cx,
                ))
                .child(self.render_sp_slider(
                    format!("tp-cust-{side_tag}-force"),
                    t("triggers-strength"),
                    format!("{}/8", cfg.strength),
                    (cfg.strength.saturating_sub(1)) as f32 / 7.0,
                    1.0 / 7.0,
                    true,
                    false,
                    f_sl,
                    cx,
                ))
                .child(self.render_sp_slider(
                    format!("tp-cust-{side_tag}-freq"),
                    t("triggers-frequency"),
                    format!("{} Hz", cfg.frequency),
                    (cfg.frequency.saturating_sub(1)) as f32 / 99.0,
                    1.0 / 99.0,
                    true,
                    false,
                    fq_sl,
                    cx,
                ))
        };

        let override_action = div()
            .flex()
            .items_center()
            .gap_2()
            .when(!profile.override_triggers, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(color(theme.text_muted))
                        .child(t("emu-passthrough")),
                )
            })
            .child(
                SpSwitch::new("tp-trig-override", profile.override_triggers)
                    .emphasized(true)
                    .on_change({
                        let view = view_weak.clone();
                        move |checked, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.override_triggers = checked;
                                this.commit_config(cx);
                            });
                        }
                    }),
            );

        let mut adaptive_card = SpSection::new(t("triggers-adaptive-card"))
            .action(override_action)
            .child(SpSettingRow::new(t("triggers-left-l2"), l2_picker).description(l2_desc))
            .child(SpDivider::horizontal())
            .child(SpSettingRow::new(t("triggers-right-r2"), r2_picker).description(r2_desc));

        let reduced = MotionPrefs::reduced(cx);
        if profile.override_triggers && profile.left_trigger_preset == TriggerPreset::Custom {
            adaptive_card = adaptive_card.child(enter_slide(
                build_custom_block(true, profile.left_custom_trigger, cx),
                "tp-cust-l2-reveal",
                BASE_MS,
                -6.0,
                reduced,
            ));
        }
        if profile.override_triggers && profile.right_trigger_preset == TriggerPreset::Custom {
            adaptive_card = adaptive_card.child(enter_slide(
                build_custom_block(false, profile.right_custom_trigger, cx),
                "tp-cust-r2-reveal",
                BASE_MS,
                -6.0,
                reduced,
            ));
        }

        let trig_dz_pct = (profile.triggers.deadzone as f32 * 100.0 / 255.0).round() as u32;
        let trig_dz_row = self.render_sp_slider(
            "tp-l2-dz-slider",
            if profile.link_triggers {
                t("overview-trigger-deadzone")
            } else {
                t("triggers-l2-dz")
            },
            format!("{trig_dz_pct}%"),
            trig_dz_pct as f32 / MAX_TRIGGER_DZ_PCT,
            1.0 / MAX_TRIGGER_DZ_PCT,
            true,
            false,
            ActiveSlider::Trigger,
            cx,
        );

        let hair_idx = HAIR_TRIGGER_STEPS
            .iter()
            .position(|&(_, th)| th == profile.triggers.hair_trigger)
            .unwrap_or(0);
        let hair_labels = || -> Vec<SharedString> {
            HAIR_TRIGGER_STEPS
                .iter()
                .map(|&(l, th)| {
                    if th == 255 {
                        t("triggers-hair-full")
                    } else {
                        SharedString::from(l)
                    }
                })
                .collect()
        };
        let hair_seg = SpSegmentedControl::new("tp-l2-hair-seg", hair_labels())
        .selected(hair_idx)
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&(_, threshold)) = HAIR_TRIGGER_STEPS.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config
                            .settings_mut_for(this.edit_mac())
                            .triggers
                            .hair_trigger = threshold;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let mut tuning_card = SpSection::new(t("triggers-tuning-card"))
            .action(
                SpSwitch::new("tp-link-trig", !profile.link_triggers)
                    .label(t("triggers-separate-l2-r2"))
                    .on_change({
                        let view = view_weak.clone();
                        move |separate, _, cx| {
                            let _ = view.update(cx, |this, cx| {
                                let s = this.config.settings_mut_for(this.edit_mac());
                                s.link_triggers = !separate;
                                this.commit_config(cx);
                            });
                        }
                    }),
            )
            .child(trig_dz_row)
            .child(SpSettingRow::new(
                if profile.link_triggers {
                    t("triggers-hair-cap")
                } else {
                    t("triggers-l2-hair-cap")
                },
                hair_seg,
            ));

        if !profile.link_triggers {
            let r2_dz_pct =
                (profile.right_trigger_tuning.deadzone as f32 * 100.0 / 255.0).round() as u32;
            let r2_dz_row = self.render_sp_slider(
                "tp-r2-dz-slider",
                t("triggers-r2-dz"),
                format!("{r2_dz_pct}%"),
                r2_dz_pct as f32 / MAX_TRIGGER_DZ_PCT,
                1.0 / MAX_TRIGGER_DZ_PCT,
                true,
                false,
                ActiveSlider::RightTriggerDz,
                cx,
            );
            let r2_hair_idx = HAIR_TRIGGER_STEPS
                .iter()
                .position(|&(_, th)| th == profile.right_trigger_tuning.hair_trigger)
                .unwrap_or(0);
            let r2_hair_seg = SpSegmentedControl::new("tp-r2-hair-seg", hair_labels())
            .selected(r2_hair_idx)
            .on_select({
                let view = view_weak.clone();
                move |idx, _, cx| {
                    if let Some(&(_, threshold)) = HAIR_TRIGGER_STEPS.get(idx) {
                        let _ = view.update(cx, |this, cx| {
                            this.config
                                .settings_mut_for(this.edit_mac())
                                .right_trigger_tuning
                                .hair_trigger = threshold;
                            this.commit_config(cx);
                        });
                    }
                }
            });
            tuning_card = tuning_card
                .child(SpDivider::horizontal())
                .child(r2_dz_row)
                .child(SpSettingRow::new(t("triggers-r2-hair-cap"), r2_hair_seg));
        }

        let rumble_slider_row = self.render_sp_slider(
            "tp-rumble-slider",
            t("triggers-rumble-intensity"),
            format!("{}%", (profile.rumble_strength * 100.0).round() as u32),
            profile.rumble_strength,
            0.05,
            true,
            !profile.enable_rumble,
            ActiveSlider::RumbleStrength,
            cx,
        );

        let test_motors = SpActionGroup::new()
            .child(
                SpActionButton::new("tp-test-left")
                    .label(t("triggers-motor-left"))
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, _| {
                                if let Some(eng) = &this.engine {
                                    eng.trigger_test_rumble(200, 0, 400);
                                }
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("tp-test-right")
                    .label(t("triggers-motor-right"))
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, _| {
                                if let Some(eng) = &this.engine {
                                    eng.trigger_test_rumble(0, 200, 400);
                                }
                            });
                        }
                    }),
            )
            .child(
                SpActionButton::new("tp-test-both")
                    .label(t("triggers-motor-both"))
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, _| {
                                if let Some(eng) = &this.engine {
                                    eng.trigger_test_rumble(200, 200, 400);
                                }
                            });
                        }
                    }),
            );

        let tuning_card = tuning_card
            .child(SpDivider::horizontal())
            .child(
                SpSettingRow::new(
                    t("triggers-rumble-feedback"),
                    SpSwitch::new("tp-rumble-sw", profile.enable_rumble)
                        .emphasized(true)
                        .on_change({
                            let view = view_weak;
                            move |checked, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    let s = this.config.settings_mut_for(this.edit_mac());
                                    s.enable_rumble = checked;
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description(t("triggers-rumble-feedback-desc")),
            )
            .child(rumble_slider_row)
            .child(SpSettingRow::new(t("triggers-test-motors"), test_motors))
            .child(meter_row(
                t("triggers-large-motor"),
                snap.rumble_large,
                theme.notice,
                &theme,
            ))
            .child(meter_row(
                t("triggers-small-motor"),
                snap.rumble_small,
                theme.notice,
                &theme,
            ));

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(theme.gray_900))
                            .child(t("triggers-title")),
                    )
                    .child(self.render_raw_output_toggle(cx)),
            )
            .child(self.card_enter(travel_card, 0, cx))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_4()
                    .child(div().flex_1().min_w(px(360.0)).child(self.card_enter(adaptive_card, 1, cx)))
                    .child(div().flex_1().min_w(px(360.0)).child(self.card_enter(tuning_card, 2, cx))),
            )
    }
}
