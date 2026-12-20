use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use crate::emu::EmulationMode;
use crate::engine::Engine;
use crate::protocol::{BtAudioRoute, BtMicRoute, Transport};
use crate::ui::platform_text;
use crate::ui::spectrum::{
    SpButton, SpDivider, SpInlineAlert, SpSection, SpSegmentedControl, SpSettingRow, SpSwitch,
    StatusTone,
};
use crate::ui::theme::{Theme, color};
use crate::ui::widgets::meter_row;
use crate::ui::{ActivePage, ActiveSlider, DsMasterView};

impl DsMasterView {
    /// Page: Audio & mic (Virtual Audio Device + Bluetooth Speaker, Mic & HD Haptics)
    pub(crate) fn render_audio_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let profile = self.config.settings_for(self.edit_mac());
        let snap = self.selected_snapshot().copied().unwrap_or_default();

        let mic_gain_row = self.render_sp_slider(
            "bt-mic-gain-slider",
            "Microphone gain",
            format!("{}%", (profile.bt_mic_gain * 100.0).round() as u32),
            (profile.bt_mic_gain / 2.0).clamp(0.0, 1.0),
            0.05,
            true,
            false,
            ActiveSlider::BtMicGain,
            cx,
        );

        let spk_vol_row = self.render_sp_slider(
            "bt-spk-vol-slider",
            "Speaker volume",
            format!("{}%", (profile.bt_speaker_volume * 100.0).round() as u32),
            profile.bt_speaker_volume,
            0.05,
            true,
            false,
            ActiveSlider::BtSpeakerVolume,
            cx,
        );

        let hap_gain_row = self.render_sp_slider(
            "bt-hap-gain-slider",
            "Haptics intensity",
            format!("{}%", (profile.bt_haptics_gain * 100.0).round() as u32),
            profile.bt_haptics_gain,
            0.05,
            true,
            !profile.bt_haptics_enabled,
            ActiveSlider::BtHapticsGain,
            cx,
        );

        let route_idx = BtAudioRoute::ALL
            .iter()
            .position(|&r| r == profile.bt_audio_route)
            .unwrap_or(0);
        let route_seg = SpSegmentedControl::new(
            "bt-audio-route-seg",
            BtAudioRoute::ALL.iter().map(|r| r.label()).collect(),
        )
        .selected(route_idx)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&route) = BtAudioRoute::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config.settings_mut_for(this.edit_mac()).bt_audio_route = route;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let mic_route_idx = BtMicRoute::ALL
            .iter()
            .position(|&r| r == profile.bt_mic_route)
            .unwrap_or(0);
        let mic_route_seg = SpSegmentedControl::new(
            "bt-mic-route-seg",
            BtMicRoute::ALL.iter().map(|r| r.label()).collect(),
        )
        .selected(mic_route_idx)
        .w_full()
        .on_select({
            let view = view_weak.clone();
            move |idx, _, cx| {
                if let Some(&route) = BtMicRoute::ALL.get(idx) {
                    let _ = view.update(cx, |this, cx| {
                        this.config.settings_mut_for(this.edit_mac()).bt_mic_route = route;
                        this.commit_config(cx);
                    });
                }
            }
        });

        let cloak_on = self
            .engine
            .as_ref()
            .is_some_and(Engine::is_cloak_enabled);

        let mic_hint = if snap.mic_muted_hw {
            "Muted on controller — press the mute button to unmute."
        } else if snap.mic_connected {
            "3.5 mm headset microphone detected."
        } else {
            "Opens automatically when an app records from the DualSense microphone."
        };
        #[cfg(target_os = "linux")]
        let mic_hint = if snap.active && snap.transport == Transport::Bluetooth {
            if snap.bt_mic_driver_conflict {
                "Bluetooth mic paused: the Linux controller driver treats audio as mute-button presses. Use USB for the microphone."
            } else if !profile.virtual_mic_device {
                "Enable the virtual microphone to see its input level."
            } else if !cloak_on {
                "Enable controller cloaking to use the Bluetooth microphone."
            } else if snap.mic_muted_hw || snap.mic_connected || snap.bt_mic_streaming {
                mic_hint
            } else {
                "Start a mic test or select the DualSense microphone in your recording app."
            }
        } else {
            mic_hint
        };

        #[cfg(target_os = "linux")]
        let mic_test = (snap.active
            && snap.transport == Transport::Bluetooth
            && profile.virtual_mic_device
            && cloak_on
            && !snap.bt_mic_driver_conflict)
            .then(|| {
                use crate::engine::mic_meter::{MicMeter, MicSource};
                let id = snap.session_id;
                let testing = self.mic_meter.as_ref().is_some_and(|m| m.session_id() == id);
                div().flex().justify_end().child(
                    SpButton::new(
                        "bt-test-mic",
                        if testing {
                            "Stop mic test"
                        } else {
                            "Test microphone"
                        },
                    )
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                this.mic_meter = if testing {
                                    None
                                } else {
                                    Some(MicMeter::start(id, MicSource::Bluetooth))
                                };
                                cx.notify();
                            });
                        }
                    }),
                )
            });
        #[cfg(not(target_os = "linux"))]
        let mic_test: Option<Div> = None;

        let mut virtual_audio_card = SpSection::new(platform_text::AUDIO_DEVICE_CARD_TITLE);

        if cfg!(target_os = "macos") {
            virtual_audio_card = virtual_audio_card.child(
                SpInlineAlert::new("Unavailable on macOS", StatusTone::Informative)
                    .body(platform_text::AUDIO_DEVICE_REQUIREMENT),
            );
        } else if platform_text::VIRTUAL_AUDIO_REQUIRES_VDS && !self.vds_available {
            virtual_audio_card = virtual_audio_card.child(
                SpInlineAlert::new("Virtual audio driver required", StatusTone::Informative)
                    .body(platform_text::AUDIO_DEVICE_REQUIREMENT)
                    .action(
                        SpButton::new("va-open-settings", platform_text::OPEN_DRIVER_SETTINGS)
                            .secondary()
                            .small()
                            .on_click({
                                let view = view_weak.clone();
                                move |_, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.page = ActivePage::Settings;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
        }

        if profile.virtual_mic_device && !cloak_on {
            let can_cloak_now = self.hidhide_available && profile.emulation != EmulationMode::None;
            let mut alert = SpInlineAlert::new("Cloaking recommended", StatusTone::Notice)
                .body(platform_text::AUDIO_CLOAK_WARNING);
            if can_cloak_now {
                alert = alert.action(
                    SpButton::new("va-enable-cloak", "Enable cloaking")
                        .accent()
                        .small()
                        .on_click({
                            let view = view_weak.clone();
                            move |_, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    if let Some(eng) = &this.engine
                                        && eng.set_cloak_enabled(true).is_ok()
                                    {
                                        this.config.cloak_physical = true;
                                        this.commit_config(cx);
                                    }
                                });
                            }
                        }),
                );
            }
            virtual_audio_card = virtual_audio_card.child(alert);
        }

        let speaker_col = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                SpSettingRow::new(
                    "Enable DualSense speaker",
                    SpSwitch::new("va-speaker-toggle", profile.virtual_speaker_device)
                        .emphasized(true)
                        .disabled(cfg!(target_os = "macos"))
                        .on_change({
                            let view = view_weak.clone();
                            move |checked, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    {
                                        let s = this.config.settings_mut_for(this.edit_mac());
                                        s.virtual_speaker_device = checked;
                                        s.virtual_audio_device =
                                            s.virtual_speaker_device || s.virtual_mic_device;
                                    }
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description(platform_text::AUDIO_SPEAKER_DESC),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(theme.text_secondary))
                            .child("Output route"),
                    )
                    .child(route_seg),
            )
            .child(spk_vol_row)
            .child(meter_row(
                "Speaker output",
                snap.bt_speaker_level,
                theme.accent_default,
                &theme,
            ))
            .child(
                div().flex().justify_end().child(
                    SpButton::new("bt-test-speaker", "Test chime")
                        .secondary()
                        .small()
                        .on_click({
                            let view = view_weak.clone();
                            move |_, cx| {
                                let _ = view.update(cx, |this, _| {
                                    if let Some(eng) = &this.engine {
                                        eng.trigger_test_bt_speaker();
                                    }
                                });
                            }
                        }),
                ),
            );

        let mic_col = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                SpSettingRow::new(
                    "Enable DualSense microphone",
                    SpSwitch::new("va-mic-toggle", profile.virtual_mic_device)
                        .emphasized(true)
                        .disabled(cfg!(target_os = "macos"))
                        .on_change({
                            let view = view_weak.clone();
                            move |next_on, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    {
                                        let s = this.config.settings_mut_for(this.edit_mac());
                                        s.virtual_mic_device = next_on;
                                        s.virtual_audio_device =
                                            s.virtual_speaker_device || s.virtual_mic_device;
                                    }
                                    if next_on && this.hidhide_available {
                                        let emu =
                                            this.config.settings_for(this.edit_mac()).emulation;
                                        if emu != EmulationMode::None
                                            && let Some(eng) = &this.engine
                                            && !eng.is_cloak_enabled()
                                            && eng.set_cloak_enabled(true).is_ok()
                                        {
                                            this.config.cloak_physical = true;
                                        }
                                    }
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description(platform_text::AUDIO_MIC_DESC),
            )
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(theme.text_secondary))
                            .child("Input route"),
                    )
                    .child(mic_route_seg),
            )
            .child(mic_gain_row)
            .child(meter_row(
                "Microphone input",
                self.mic_meter_level().unwrap_or(snap.bt_mic_level),
                theme.positive,
                &theme,
            ))
            .children(mic_test)
            .when(snap.transport == Transport::Usb, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(color(theme.text_muted))
                        .child(platform_text::USB_MIC_NOTE),
                )
            })
            .child(
                div()
                    .text_xs()
                    .text_color(color(if snap.mic_muted_hw {
                        theme.notice
                    } else {
                        theme.text_muted
                    }))
                    .child(mic_hint),
            );

        virtual_audio_card = virtual_audio_card
            .child(SpDivider::horizontal())
            .child(
                div()
                    .flex()
                    .gap_6()
                    .child(speaker_col)
                    .child(SpDivider::vertical())
                    .child(mic_col),
            );

        let haptics_card = SpSection::new("Bluetooth HD haptics")
            .action(
                SpButton::new("bt-test-haptics", "Test HD haptics")
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, _| {
                                if let Some(eng) = &this.engine {
                                    eng.trigger_test_bt_haptics();
                                }
                            });
                        }
                    }),
            )
            .child(
                SpSettingRow::new(
                    "Audio-to-Haptics",
                    SpSwitch::new("bt-hap-toggle", profile.bt_haptics_enabled)
                        .emphasized(true)
                        .on_change({
                            let view = view_weak;
                            move |checked, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    let s = this.config.settings_mut_for(this.edit_mac());
                                    s.bt_haptics_enabled = checked;
                                    this.commit_config(cx);
                                });
                            }
                        }),
                )
                .description(
                    "Vibrate the controller in sync with PC bass and sound effects (replaces standard game rumble)",
                ),
            )
            .child(hap_gain_row)
            .child(meter_row(
                "Haptics output",
                snap.bt_haptics_level,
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
                            .child("Audio & mic"),
                    )
                    .child(self.render_raw_output_toggle(cx)),
            )
            .child(self.card_enter(virtual_audio_card, 0, cx))
            .child(self.card_enter(haptics_card, 1, cx))
    }
}
