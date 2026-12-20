use gpui::{ClipboardItem, Context, Div, div, prelude::*};

use super::page_header;
use crate::protocol::{BatteryStatus, Transport};
use crate::ui::spectrum::{SpButton, SpSection, SpSettingRow, SpStatusLight, StatusTone};
use crate::ui::theme::Theme;
use crate::ui::widgets::info_kv_tile;
use crate::ui::{
    ActiveSlider, BT_IDLE_MAX_MINS, DsMasterView, NOTICE_ERROR_TTL, NOTICE_TTL, fmt_hms,
};

impl DsMasterView {
    /// Page: Device info & hardware diagnostics
    pub(crate) fn render_device_info_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let view_weak = cx.entity().downgrade();
        let connected = !self.handles.is_empty();
        let snap = self.selected_snapshot().copied().unwrap_or_default();

        let model_str = if !connected {
            "Disconnected".to_owned()
        } else if snap.is_edge {
            "DualSense Edge".to_owned()
        } else {
            "DualSense".to_owned()
        };
        let vid_pid_str = if connected && snap.product_id != 0 {
            format!("0x054C:0x{:04X}", snap.product_id)
        } else {
            "—".to_owned()
        };
        let mac_str = if connected && snap.mac_address != [0; 6] {
            let m = snap.mac_address;
            format!(
                "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                m[0], m[1], m[2], m[3], m[4], m[5]
            )
        } else {
            "Unavailable".to_owned()
        };
        let transport_str = if !connected {
            "—"
        } else {
            match snap.transport {
                Transport::Usb => "USB",
                Transport::Bluetooth => "Bluetooth",
            }
        };
        let fw_str = if connected && snap.firmware_version != 0 {
            format!("0x{:08X}", snap.firmware_version)
        } else {
            "Unavailable".to_owned()
        };
        let hw_str = if connected && snap.hardware_version != 0 {
            format!("0x{:08X}", snap.hardware_version)
        } else {
            "Unavailable".to_owned()
        };
        let fw_date_raw = String::from_utf8_lossy(&snap.firmware_date);
        let fw_date_trimmed = fw_date_raw.trim_matches('\0').trim();
        let fw_date_str = if connected && !fw_date_trimmed.is_empty() {
            fw_date_trimmed.to_owned()
        } else {
            "Unavailable".to_owned()
        };
        let batt_str = if !connected {
            "—".to_owned()
        } else {
            let st = match snap.battery_status {
                BatteryStatus::Charging => "Charging",
                BatteryStatus::Full => "Full",
                BatteryStatus::Discharging => "Discharging",
                BatteryStatus::TempOrVoltageError => "Temp/Volt Err",
                BatteryStatus::Unknown => "Unknown",
            };
            format!("{}% ({st})", snap.battery_percent)
        };
        let poll_str = if connected {
            format!("{:.0} Hz", snap.polling_hz)
        } else {
            "—".to_owned()
        };
        let conn_dur = if connected {
            fmt_hms(snap.connected_secs)
        } else {
            "00:00:00".to_owned()
        };
        let idle_dur = if connected {
            fmt_hms(snap.idle_secs)
        } else {
            "00:00:00".to_owned()
        };
        let audio_str = if !connected {
            "—".to_owned()
        } else {
            let hp = if snap.headphone_connected {
                "Jack In"
            } else {
                "No Jack"
            };
            let mic = if snap.mic_muted_hw {
                "Mic Muted"
            } else if snap.mic_connected {
                "Mic Ready"
            } else {
                "Internal Mic"
            };
            format!("{hp} · {mic}")
        };

        let copy_summary = format!(
            "Model: {model_str}\nVID:PID: {vid_pid_str}\nMAC: {mac_str}\nTransport: {transport_str}\nFirmware: {fw_str}\nBuild Date: {fw_date_str}\nHardware: {hw_str}\nBattery: {batt_str}\nPolling: {poll_str}\nConnected: {conn_dur}\nIdle: {idle_dur}\nAudio: {audio_str}"
        );

        let info_card = SpSection::new("Hardware diagnostics")
            .action(
                SpButton::new("di-copy-btn", "Copy info")
                    .secondary()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy_summary.clone()));
                            let _ = view.update(cx, |this, cx| {
                                this.set_status_notice(
                                    "Device info copied to clipboard",
                                    Some(NOTICE_TTL),
                                );
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .child(info_kv_tile("Controller Model", model_str, &theme))
                    .child(info_kv_tile("VID : PID", vid_pid_str, &theme))
                    .child(info_kv_tile("MAC Address", mac_str, &theme))
                    .child(info_kv_tile("Transport", transport_str, &theme))
                    .child(info_kv_tile("Firmware Version", fw_str, &theme))
                    .child(info_kv_tile("Firmware Build", fw_date_str, &theme))
                    .child(info_kv_tile("Hardware Version", hw_str, &theme))
                    .child(info_kv_tile("Battery", batt_str, &theme))
                    .child(info_kv_tile("Polling Rate", poll_str, &theme))
                    .child(info_kv_tile("Connection Time", conn_dur, &theme))
                    .child(info_kv_tile("Idle Time", idle_dur, &theme))
                    .child(info_kv_tile("Audio / Mic", audio_str, &theme)),
            );

        let caps = [
            "Adaptive Triggers",
            "Haptic Feedback",
            "Lightbar RGB",
            "Player Indicator LEDs",
            "Mic Mute LED",
            "Touchpad",
            "Motion IMU",
            "Dual Rumble Motors",
        ];
        let cap_tone = if connected {
            StatusTone::Positive
        } else {
            StatusTone::Neutral
        };
        let mut caps_grid = div().flex().flex_wrap().gap_x_5().gap_y_3();
        for cap in caps {
            caps_grid = caps_grid.child(SpStatusLight::new(cap, cap_tone));
        }

        let bt_idle_mins = self.config.bt_idle_disconnect_mins;
        let selected_bt_mac = self
            .selected_snapshot()
            .filter(|s| s.transport == Transport::Bluetooth && s.mac_address != [0; 6])
            .map(|s| s.mac_address);

        let bt_controls = div().flex().items_center().when_some(selected_bt_mac, |d, mac| {
            d.child(
                SpButton::new("di-bt-disc-now", "Disconnect Bluetooth")
                    .negative()
                    .small()
                    .on_click({
                        let view = view_weak.clone();
                        move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                if let Some(engine) = &this.engine {
                                    match engine.disconnect_bluetooth_mac(mac) {
                                        Ok(()) => this.set_status_notice(
                                            "Bluetooth controller disconnected",
                                            Some(NOTICE_TTL),
                                        ),
                                        Err(e) => this.set_status_notice(
                                            format!("Bluetooth disconnect failed: {e}"),
                                            Some(NOTICE_ERROR_TTL),
                                        ),
                                    }
                                    cx.notify();
                                }
                            });
                        }
                    }),
            )
        });

        let bt_power_card = SpSection::new("Bluetooth power")
            .child(
                SpSettingRow::new("Bluetooth auto-disconnect", bt_controls)
                    .description("Drop Bluetooth after inactivity so the controller powers off"),
            )
            .child(self.render_sp_slider(
                "di-bt-idle-slider",
                "Inactivity timeout",
                if bt_idle_mins == 0 {
                    "Off".to_owned()
                } else {
                    format!("{bt_idle_mins} min")
                },
                f32::from(bt_idle_mins.min(BT_IDLE_MAX_MINS)) / f32::from(BT_IDLE_MAX_MINS),
                1.0 / f32::from(BT_IDLE_MAX_MINS),
                true,
                false,
                ActiveSlider::BtIdleMinutes,
                cx,
            ));

        let caps_card = SpSection::new("Supported device features").child(caps_grid);

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(page_header(
                "Device info",
                "Live DualSense firmware, hardware identifiers, and capability status",
                &theme,
            ))
            .child(self.card_enter(info_card, 0, cx))
            .child(self.card_enter(bt_power_card, 1, cx))
            .child(self.card_enter(caps_card, 2, cx))
    }
}
