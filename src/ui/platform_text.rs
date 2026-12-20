//! Platform-specific UI wording backed by Project Fluent `$os` selectors.
//!
//! Every user-visible string that names an OS component (drivers, sound system, autostart)
//! resolves through `crate::i18n::t_os*` so render code needs no `#[cfg]`s and updates live
//! when the user switches languages.

use gpui::SharedString;

use crate::emu::EmulationMode;
use crate::i18n::{t, t_os, t_os_args_str, t_os_str};

/// Non-translatable OS keycap labels and config path fallbacks.
pub const QUICK_KEY_LEFT_META: &str = if cfg!(windows) {
    "Win"
} else if cfg!(target_os = "macos") {
    "Cmd"
} else {
    "Super"
};

pub const QUICK_KEY_RIGHT_META: &str = if cfg!(windows) {
    "RWin"
} else if cfg!(target_os = "macos") {
    "RCmd"
} else {
    "RSuper"
};

pub const CONFIG_PATH_FALLBACK: &str = if cfg!(windows) {
    "%APPDATA%\\DSMaster\\profiles.toml"
} else if cfg!(target_os = "macos") {
    "~/Library/Application Support/DSMaster/profiles.toml"
} else {
    "~/.config/DSMaster/profiles.toml"
};

/// Whether the virtual speaker / microphone devices depend on the Virtual DualSense
/// backend. On Windows they are USB audio interfaces of the usbip-win2 virtual DualSense;
/// on Linux they are plain PipeWire / PulseAudio devices with no driver prerequisite.
pub const VIRTUAL_AUDIO_REQUIRES_VDS: bool = cfg!(windows);

// ---- Virtual controller backends -------------------------------------------------
pub fn vds_missing_notice() -> SharedString {
    t_os("platform-vds-missing-notice")
}
pub fn vigem_missing_notice() -> SharedString {
    t_os("platform-vigem-missing-notice")
}
pub fn vds_tooltip_ready() -> SharedString {
    t_os("platform-vds-tooltip-ready")
}
pub fn vds_tooltip_missing() -> SharedString {
    t_os("platform-vds-tooltip-missing")
}

// ---- Cloak ----------------------------------------------------------------------
pub fn cloak_unavailable_notice() -> SharedString {
    t_os("platform-cloak-unavailable-notice")
}
pub fn cloak_error_prefix() -> String {
    t_os_str("platform-cloak-error-prefix")
}
pub fn cloak_tooltip_on() -> SharedString {
    t_os("platform-cloak-tooltip-on")
}
pub fn cloak_tooltip_off() -> SharedString {
    t_os("platform-cloak-tooltip-off")
}

// ---- Audio page -----------------------------------------------------------------
pub fn audio_device_card_title() -> SharedString {
    t_os("platform-audio-device-card-title")
}
pub fn audio_device_requirement() -> SharedString {
    t_os("platform-audio-device-requirement")
}
pub fn usb_mic_note() -> SharedString {
    t_os("platform-usb-mic-note")
}
pub fn open_driver_settings() -> SharedString {
    t_os("platform-open-driver-settings")
}
pub fn audio_cloak_warning() -> SharedString {
    t_os("platform-audio-cloak-warning")
}
pub fn audio_speaker_desc() -> SharedString {
    t_os("platform-audio-speaker-desc")
}
pub fn audio_mic_desc() -> SharedString {
    t_os("platform-audio-mic-desc")
}

// ---- Mic button → system microphone ---------------------------------------------
pub fn sys_mic_badge() -> String {
    t_os_str("platform-sys-mic-badge")
}
pub fn sys_mic_toggle_title() -> SharedString {
    t_os("platform-sys-mic-toggle-title")
}
pub fn sys_mic_toggle_desc() -> SharedString {
    t_os("platform-sys-mic-toggle-desc")
}
pub fn sys_mic_locked_info() -> SharedString {
    t_os("platform-sys-mic-locked-info")
}

// ---- Hotkeys --------------------------------------------------------------------
pub fn hotkey_record_prompt() -> SharedString {
    t_os("platform-hotkey-record-prompt")
}
pub fn macro_step_record_prompt() -> SharedString {
    t_os("platform-macro-step-record-prompt")
}

// ---- Settings: startup & tray ---------------------------------------------------
pub fn separate_battery_tray_desc() -> SharedString {
    t_os("platform-separate-battery-tray-desc")
}
pub fn run_at_startup_title() -> SharedString {
    t_os("platform-run-at-startup-title")
}
pub fn run_at_startup_desc() -> SharedString {
    t_os("platform-run-at-startup-desc")
}
pub fn run_at_startup_error_prefix() -> String {
    t_os_str("platform-run-at-startup-error-prefix")
}

// ---- Settings: drivers / permissions --------------------------------------------
pub fn drivers_card_title() -> SharedString {
    t_os("platform-drivers-card-title")
}
pub fn settings_subtitle() -> SharedString {
    t_os("platform-settings-subtitle")
}
pub fn vigem_row_title() -> SharedString {
    t_os("platform-vigem-row-title")
}
pub fn vigem_row_desc() -> SharedString {
    t_os("platform-vigem-row-desc")
}
pub fn hidhide_row_title() -> SharedString {
    t_os("platform-hidhide-row-title")
}
pub fn hidhide_row_desc() -> SharedString {
    if cfg!(all(windows, target_arch = "aarch64")) {
        t("platform-hidhide-row-desc-arm64")
    } else {
        t_os("platform-hidhide-row-desc")
    }
}
pub fn vds_row_title() -> SharedString {
    t_os("platform-vds-row-title")
}
pub fn vds_row_desc() -> SharedString {
    t_os("platform-vds-row-desc")
}
pub fn driver_install_button() -> SharedString {
    t_os("platform-driver-install-button")
}
pub fn driver_status_ok() -> SharedString {
    t_os("platform-driver-status-ok")
}
pub fn driver_status_missing() -> SharedString {
    t_os("platform-driver-status-missing")
}
pub fn driver_phase_downloading() -> SharedString {
    t_os("platform-driver-phase-downloading")
}
pub fn driver_phase_running() -> SharedString {
    t_os("platform-driver-phase-running")
}
pub fn drivers_missing_hint() -> SharedString {
    t_os("platform-drivers-missing-hint")
}
pub fn drivers_refreshed_notice() -> SharedString {
    t_os("platform-drivers-refreshed-notice")
}

// ---- Settings: notifications / config -------------------------------------------
pub fn custom_popup_desc() -> SharedString {
    t_os("platform-custom-popup-desc")
}

/// Windows uses ViGEmBus for DualShock 4. Linux creates it through the same device as DualSense.
pub fn missing_emulation_notice(
    mode: EmulationMode,
    xbox_available: bool,
    dualsense_available: bool,
) -> Option<SharedString> {
    let (available, notice) = match mode {
        EmulationMode::None => return None,
        EmulationMode::DualSense => (dualsense_available, vds_missing_notice()),
        EmulationMode::DualShock4 if cfg!(target_os = "linux") => {
            (dualsense_available, vds_missing_notice())
        }
        EmulationMode::Xbox360 | EmulationMode::DualShock4 => {
            (xbox_available, vigem_missing_notice())
        }
    };
    (!available).then_some(notice)
}

pub fn driver_install_started(name: &str) -> String {
    t_os_args_str("platform-driver-install-started", &[("name", name.into())])
}

pub fn driver_install_running(name: &str) -> String {
    t_os_args_str("platform-driver-install-running", &[("name", name.into())])
}

pub fn driver_installed_restart(name: &str) -> String {
    t_os_args_str("platform-driver-installed-restart", &[("name", name.into())])
}

pub fn driver_installed(name: &str) -> String {
    t_os_args_str("platform-driver-installed", &[("name", name.into())])
}

pub fn driver_install_incomplete(name: &str) -> String {
    t_os_args_str("platform-driver-install-incomplete", &[("name", name.into())])
}

pub fn driver_install_failed(name: &str, err: &str) -> String {
    t_os_args_str(
        "platform-driver-install-failed",
        &[("name", name.into()), ("err", err.into())],
    )
}

pub fn driver_footer_downloading(name: &str) -> String {
    t_os_args_str("platform-driver-footer-downloading", &[("name", name.into())])
}

pub fn driver_footer_running(name: &str) -> String {
    t_os_args_str("platform-driver-footer-running", &[("name", name.into())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::format_en_for_os;

    const ALL_KEYS: &[&str] = &[
        "platform-vds-missing-notice",
        "platform-vigem-missing-notice",
        "platform-vds-tooltip-ready",
        "platform-vds-tooltip-missing",
        "platform-cloak-unavailable-notice",
        "platform-cloak-error-prefix",
        "platform-cloak-tooltip-on",
        "platform-cloak-tooltip-off",
        "platform-audio-device-card-title",
        "platform-audio-device-requirement",
        "platform-usb-mic-note",
        "platform-open-driver-settings",
        "platform-audio-cloak-warning",
        "platform-audio-speaker-desc",
        "platform-audio-mic-desc",
        "platform-sys-mic-badge",
        "platform-sys-mic-toggle-title",
        "platform-sys-mic-toggle-desc",
        "platform-sys-mic-locked-info",
        "platform-hotkey-record-prompt",
        "platform-macro-step-record-prompt",
        "platform-separate-battery-tray-desc",
        "platform-run-at-startup-title",
        "platform-run-at-startup-desc",
        "platform-run-at-startup-error-prefix",
        "platform-drivers-card-title",
        "platform-settings-subtitle",
        "platform-vigem-row-title",
        "platform-vigem-row-desc",
        "platform-hidhide-row-title",
        "platform-hidhide-row-desc",
        "platform-vds-row-title",
        "platform-vds-row-desc",
        "platform-driver-install-button",
        "platform-driver-status-ok",
        "platform-driver-status-missing",
        "platform-driver-phase-downloading",
        "platform-driver-phase-running",
        "platform-drivers-missing-hint",
        "platform-drivers-refreshed-notice",
        "platform-custom-popup-desc",
    ];

    fn check_linux_text(label: &str, message: &str) {
        const FORBIDDEN: &[&str] = &[
            "windows",
            "vigem",
            "hidhide",
            "usbip",
            "registry",
            "%appdata%",
            "installer",
            "win mic",
            "signing in",
            "uinput",
            "uhid",
            "evdev",
            "pkexec",
            "udev",
            "xdg",
        ];
        let lower = message.to_ascii_lowercase();
        assert!(!lower.is_empty(), "{label} is empty");
        for &word in FORBIDDEN {
            assert!(
                !lower.contains(word),
                "{label} mentions {word:?}: {message}"
            );
        }
    }

    fn check_macos_text(label: &str, message: &str) {
        const FORBIDDEN: &[&str] = &[
            "windows",
            "vigem",
            "hidhide",
            "usbip",
            "registry",
            "%appdata%",
            "uinput",
            "uhid",
            "evdev",
            "pkexec",
            "udev",
            "xdg",
            "pipewire",
            "pulseaudio",
        ];
        let lower = message.to_ascii_lowercase();
        assert!(!lower.is_empty(), "{label} is empty");
        for &word in FORBIDDEN {
            assert!(
                !lower.contains(word),
                "{label} mentions {word:?}: {message}"
            );
        }
    }

    #[test]
    fn platform_strings_have_all_variants_and_plain_language() {
        for &key in ALL_KEYS {
            let win = format_en_for_os(key, "windows", &[]);
            let linux = format_en_for_os(key, "linux", &[]);
            let macos = format_en_for_os(key, "macos", &[]);
            assert!(!win.is_empty(), "{key} has an empty Windows string");
            check_linux_text(key, &linux);
            check_macos_text(key, &macos);
        }
    }

    #[test]
    fn mode_notices_follow_the_selected_backend() {
        use EmulationMode::*;
        assert!(missing_emulation_notice(EmulationMode::None, false, false).is_none());
        assert!(missing_emulation_notice(Xbox360, true, false).is_none());
        assert!(missing_emulation_notice(Xbox360, false, true).is_some());
        assert!(missing_emulation_notice(DualSense, true, false).is_some());
        assert!(missing_emulation_notice(DualSense, false, true).is_none());
        if cfg!(target_os = "linux") {
            assert_eq!(
                missing_emulation_notice(DualShock4, true, false),
                Some(vds_missing_notice())
            );
            assert!(missing_emulation_notice(DualShock4, false, true).is_none());
        } else {
            assert!(missing_emulation_notice(DualShock4, true, false).is_none());
            assert_eq!(
                missing_emulation_notice(DualShock4, false, true),
                Some(vigem_missing_notice())
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn permission_messages_use_plain_language() {
        let name = "Virtual controllers";
        for message in [
            format_en_for_os("platform-driver-install-started", "linux", &[("name", name.into())]),
            format_en_for_os("platform-driver-install-running", "linux", &[("name", name.into())]),
            format_en_for_os("platform-driver-installed-restart", "linux", &[("name", name.into())]),
            format_en_for_os("platform-driver-installed", "linux", &[("name", name.into())]),
            format_en_for_os("platform-driver-install-incomplete", "linux", &[("name", name.into())]),
            format_en_for_os(
                "platform-driver-install-failed",
                "linux",
                &[("name", name.into()), ("err", "denied".into())],
            ),
            format_en_for_os("platform-driver-footer-downloading", "linux", &[("name", name.into())]),
            format_en_for_os("platform-driver-footer-running", "linux", &[("name", name.into())]),
        ] {
            check_linux_text("permission message", &message);
        }
    }

    #[test]
    fn selected_variant_matches_target() {
        if cfg!(target_os = "linux") {
            assert_eq!(format_en_for_os("platform-run-at-startup-title", "linux", &[]), "Launch at login");
            assert_eq!(format_en_for_os("platform-vigem-row-title", "linux", &[]), "Virtual controllers");
            assert!(!VIRTUAL_AUDIO_REQUIRES_VDS);
        } else if cfg!(target_os = "macos") {
            assert_eq!(format_en_for_os("platform-run-at-startup-title", "macos", &[]), "Launch at login");
            assert_eq!(QUICK_KEY_LEFT_META, "Cmd");
            assert!(!VIRTUAL_AUDIO_REQUIRES_VDS);
        } else {
            assert_eq!(format_en_for_os("platform-run-at-startup-title", "windows", &[]), "Launch at Windows startup");
            assert!(VIRTUAL_AUDIO_REQUIRES_VDS);
        }
    }
}
