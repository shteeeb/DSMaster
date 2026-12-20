use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Deserializer, Serialize};

use super::dsu::DEFAULT_DSU_PORT;
use super::dsx_udp::DEFAULT_DSX_UDP_PORT;
use super::profile::ControllerProfile;

/// UI color theme preference persisted in `AppConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub fn label(self) -> gpui::SharedString {
        match self {
            Self::Dark => crate::i18n::t("enum-theme-dark"),
            Self::Light => crate::i18n::t("enum-theme-light"),
            Self::System => crate::i18n::t("enum-theme-system"),
        }
    }
}

/// Curated surface color palette paired across Dark and Light modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemePalette {
    #[default]
    Graphite,
    MidnightSlate,
    Catppuccin,
    Obsidian,
}

impl ThemePalette {
    pub const ALL: [Self; 4] = [
        Self::Graphite,
        Self::MidnightSlate,
        Self::Catppuccin,
        Self::Obsidian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::MidnightSlate => "Midnight Slate",
            Self::Graphite => "Graphite",
            Self::Catppuccin => "Catppuccin",
            Self::Obsidian => "Obsidian",
        }
    }

    /// Variant tag displayed alongside the palette name for the active Dark/Light polarity.
    pub fn variant_label(self, is_dark: bool) -> &'static str {
        match (self, is_dark) {
            (Self::MidnightSlate, true) => "Slate",
            (Self::MidnightSlate, false) => "Daylight",
            (Self::Graphite, true) => "Dark",
            (Self::Graphite, false) => "Light",
            (Self::Catppuccin, true) => "Mocha",
            (Self::Catppuccin, false) => "Latte",
            (Self::Obsidian, true) => "OLED",
            (Self::Obsidian, false) => "Paper",
        }
    }

    /// Full display name for status badges (e.g. `"Catppuccin Mocha"`, `"Daylight"`).
    pub fn full_label(self, is_dark: bool) -> &'static str {
        match (self, is_dark) {
            (Self::MidnightSlate, true) => "Midnight Slate",
            (Self::MidnightSlate, false) => "Daylight",
            (Self::Graphite, true) => "Graphite Dark",
            (Self::Graphite, false) => "Graphite Light",
            (Self::Catppuccin, true) => "Catppuccin Mocha",
            (Self::Catppuccin, false) => "Catppuccin Latte",
            (Self::Obsidian, true) => "Obsidian OLED",
            (Self::Obsidian, false) => "Paper Light",
        }
    }

    /// Signature default accent used when `ThemeAccent::PaletteDefault` is selected.
    pub fn default_accent(self) -> ThemeAccent {
        match self {
            Self::MidnightSlate => ThemeAccent::Teal,
            Self::Graphite => ThemeAccent::Cobalt,
            Self::Catppuccin => ThemeAccent::Mauve,
            Self::Obsidian => ThemeAccent::Emerald,
        }
    }
}

/// Curated accent preference persisted in `AppConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeAccent {
    #[default]
    PaletteDefault,
    Teal,
    Cobalt,
    Mauve,
    Amber,
    Coral,
    Emerald,
    MatchLightbar,
}

impl ThemeAccent {
    /// The 6 manually selectable curated swatch presets.
    pub const SWATCHES: [Self; 6] = [
        Self::Teal,
        Self::Cobalt,
        Self::Mauve,
        Self::Amber,
        Self::Coral,
        Self::Emerald,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PaletteDefault => "Default",
            Self::Teal => "Glacial Teal",
            Self::Cobalt => "Cobalt",
            Self::Mauve => "Mauve",
            Self::Amber => "Amber",
            Self::Coral => "Coral",
            Self::Emerald => "Emerald",
            Self::MatchLightbar => "Lightbar",
        }
    }
}

/// Selects which DualSense SVG artwork to display in custom notification popups.
/// `AutoWhite` and `AutoBlack` automatically match DualSense vs DualSense Edge from USB/BT PID;
/// manual variants let the user override both model and shell color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ControllerAppearance {
    #[default]
    AutoWhite,
    AutoBlack,
    DualSenseWhite,
    DualSenseBlack,
    DualSenseEdgeWhite,
    DualSenseEdgeBlack,
}

impl ControllerAppearance {
    pub const ALL: [Self; 6] = [
        Self::AutoWhite,
        Self::AutoBlack,
        Self::DualSenseWhite,
        Self::DualSenseBlack,
        Self::DualSenseEdgeWhite,
        Self::DualSenseEdgeBlack,
    ];

    pub fn label(self) -> gpui::SharedString {
        match self {
            Self::AutoWhite => crate::i18n::t("enum-appear-auto-white"),
            Self::AutoBlack => crate::i18n::t("enum-appear-auto-black"),
            Self::DualSenseWhite => crate::i18n::t("enum-appear-ds-white"),
            Self::DualSenseBlack => crate::i18n::t("enum-appear-ds-black"),
            Self::DualSenseEdgeWhite => crate::i18n::t("enum-appear-edge-white"),
            Self::DualSenseEdgeBlack => crate::i18n::t("enum-appear-edge-black"),
        }
    }

    /// Resolves `(is_edge, is_black)` using the detected controller model when in Auto mode.
    pub fn resolve(self, detected_is_edge: bool) -> (bool, bool) {
        match self {
            Self::AutoWhite => (detected_is_edge, false),
            Self::AutoBlack => (detected_is_edge, true),
            Self::DualSenseWhite => (false, false),
            Self::DualSenseBlack => (false, true),
            Self::DualSenseEdgeWhite => (true, false),
            Self::DualSenseEdgeBlack => (true, true),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NamedProfile {
    pub name: String,
    /// Executable file names (lowercase) that switch to this profile when they take focus.
    /// Older configs stored a single `linked_exe`.
    #[serde(default, alias = "linked_exe", deserialize_with = "one_or_many")]
    pub games: Vec<String>,
    pub settings: ControllerProfile,
}

impl NamedProfile {
    pub fn has_game(&self, exe: &str) -> bool {
        self.games.iter().any(|g| g.eq_ignore_ascii_case(exe))
    }
}

fn one_or_many<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(d)? {
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    })
}

fn default_true() -> bool {
    true
}

fn default_dsu_port() -> u16 {
    DEFAULT_DSU_PORT
}

fn default_dsx_udp_port() -> u16 {
    DEFAULT_DSX_UDP_PORT
}

fn default_popup_scale() -> u16 {
    100
}

fn default_popup_volume() -> u8 {
    50
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub active_profile: String,
    pub cloak_physical: bool,
    pub auto_switch_profiles: bool,
    #[serde(default = "default_true")]
    pub work_in_background: bool,
    pub start_minimized: bool,
    #[serde(default)]
    pub separate_battery_tray_icon: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default = "default_true")]
    pub notify_connect_disconnect: bool,
    #[serde(default = "default_true")]
    pub notify_low_battery: bool,
    #[serde(default = "default_true")]
    pub custom_popup_notifications: bool,
    #[serde(default = "default_true")]
    pub popup_sound_enabled: bool,
    #[serde(default = "default_popup_volume")]
    pub popup_volume_percent: u8,
    #[serde(default = "default_popup_scale")]
    pub popup_scale_percent: u16,
    #[serde(default)]
    pub controller_appearance: ControllerAppearance,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub theme_palette: ThemePalette,
    #[serde(default)]
    pub theme_accent: ThemeAccent,
    #[serde(default)]
    pub reduce_motion: bool,
    /// Optional BCP-47 language override (`None` follows the OS display language).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default)]
    pub bt_idle_disconnect_mins: u16,
    #[serde(default)]
    pub dsu_enabled: bool,
    #[serde(default = "default_dsu_port")]
    pub dsu_port: u16,
    #[serde(default)]
    pub dsx_udp_enabled: bool,
    #[serde(default = "default_dsx_udp_port")]
    pub dsx_udp_port: u16,
    /// "Not now" was clicked on the Linux first-run permission setup banner. Only written
    /// once set, so configs that never showed the banner (Windows) are unchanged.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub setup_prompt_dismissed: bool,
    /// Controllers pinned to a profile, by MAC (see [`mac_key`]). Unpinned ones follow
    /// `active_profile`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub controller_profiles: BTreeMap<String, String>,
    pub profiles: Vec<NamedProfile>,
}

/// Config key for a controller: its MAC as lowercase hex.
pub fn mac_key(mac: [u8; 6]) -> String {
    mac.iter().map(|b| format!("{b:02x}")).collect()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_profile: "Default".to_owned(),
            cloak_physical: false,
            auto_switch_profiles: true,
            work_in_background: true,
            start_minimized: false,
            separate_battery_tray_icon: false,
            auto_check_updates: true,
            notifications_enabled: true,
            notify_connect_disconnect: true,
            notify_low_battery: true,
            custom_popup_notifications: true,
            popup_sound_enabled: true,
            popup_volume_percent: 50,
            popup_scale_percent: 100,
            controller_appearance: ControllerAppearance::AutoWhite,
            theme_mode: ThemeMode::Dark,
            theme_palette: ThemePalette::Graphite,
            theme_accent: ThemeAccent::PaletteDefault,
            reduce_motion: false,
            language: None,
            bt_idle_disconnect_mins: 0,
            dsu_enabled: false,
            dsu_port: default_dsu_port(),
            dsx_udp_enabled: false,
            dsx_udp_port: default_dsx_udp_port(),
            setup_prompt_dismissed: false,
            controller_profiles: BTreeMap::new(),
            profiles: vec![NamedProfile {
                name: "Default".to_owned(),
                games: Vec::new(),
                settings: ControllerProfile::default(),
            }],
        }
    }
}

impl AppConfig {
    /// The profile a controller is pinned to, if that profile still exists.
    pub fn pinned_profile(&self, mac: [u8; 6]) -> Option<&str> {
        self.controller_profiles
            .get(&mac_key(mac))
            .filter(|name| self.profiles.iter().any(|p| &p.name == *name))
            .map(String::as_str)
    }

    /// Profile a controller uses: its pin, else the active one.
    pub fn profile_name_for(&self, mac: [u8; 6]) -> &str {
        self.pinned_profile(mac).unwrap_or(&self.active_profile)
    }

    pub fn settings_mut_for(&mut self, mac: [u8; 6]) -> &mut ControllerProfile {
        let name = self.profile_name_for(mac).to_owned();
        match self.profiles.iter().position(|p| p.name == name) {
            Some(i) => &mut self.profiles[i].settings,
            None => self.active_settings_mut(),
        }
    }

    pub fn settings_for(&self, mac: [u8; 6]) -> ControllerProfile {
        let name = self.profile_name_for(mac);
        self.profiles
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.settings)
            .unwrap_or_else(|| self.active_settings())
    }

    pub fn active_settings(&self) -> ControllerProfile {
        self.profiles
            .iter()
            .find(|p| p.name == self.active_profile)
            .or_else(|| self.profiles.first())
            .map(|p| p.settings)
            .unwrap_or_default()
    }

    pub fn active_settings_mut(&mut self) -> &mut ControllerProfile {
        if let Some(idx) = self
            .profiles
            .iter()
            .position(|p| p.name == self.active_profile)
        {
            return &mut self.profiles[idx].settings;
        }
        if self.profiles.is_empty() {
            self.profiles.push(NamedProfile {
                name: "Default".to_owned(),
                games: Vec::new(),
                settings: ControllerProfile::default(),
            });
            self.active_profile = "Default".to_owned();
        }
        &mut self.profiles[0].settings
    }
}

/// `%APPDATA%\DSMaster\profiles.toml` on Windows.
#[cfg(windows)]
pub fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("DSMaster").join("profiles.toml"))
}

/// `$XDG_CONFIG_HOME/DSMaster/profiles.toml` (default `~/.config/DSMaster/profiles.toml`) on Linux.
#[cfg(target_os = "linux")]
pub fn config_path() -> Option<PathBuf> {
    xdg_config_home(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    )
    .map(|base| base.join("DSMaster").join("profiles.toml"))
}

/// Resolves the XDG config base directory; relative `XDG_CONFIG_HOME` values are ignored per spec.
#[cfg(target_os = "linux")]
fn xdg_config_home(
    xdg_config_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if let Some(dir) = xdg_config_home.map(PathBuf::from) {
        if dir.is_absolute() {
            return Some(dir);
        }
    }
    let home = PathBuf::from(home?);
    home.is_absolute().then(|| home.join(".config"))
}

/// `~/Library/Application Support/DSMaster/profiles.toml` on macOS.
#[cfg(target_os = "macos")]
pub fn config_path() -> Option<PathBuf> {
    macos_config_home(std::env::var_os("HOME"))
        .map(|base| base.join("DSMaster").join("profiles.toml"))
}

#[cfg(target_os = "macos")]
fn macos_config_home(home: Option<std::ffi::OsString>) -> Option<PathBuf> {
    let home = PathBuf::from(home?);
    home.is_absolute()
        .then(|| home.join("Library").join("Application Support"))
}

const CONFIG_DIR_UNAVAILABLE: &str = if cfg!(windows) {
    "APPDATA environment variable not set"
} else if cfg!(target_os = "macos") {
    "HOME environment variable not set"
} else {
    "Neither XDG_CONFIG_HOME nor HOME is set"
};

pub fn open_config_dir() -> Result<(), String> {
    let Some(path) = config_path() else {
        return Err(CONFIG_DIR_UNAVAILABLE.to_owned());
    };
    let Some(dir) = path.parent() else {
        return Err("Invalid config directory".to_owned());
    };
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = std::process::Command::new(opener)
        .arg(dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    // Reap the launcher process on a background thread so `xdg-open` never becomes a zombie.
    #[cfg(unix)]
    let _ = std::thread::Builder::new()
        .name("ds-open-dir".to_owned())
        .spawn(move || {
            let _ = child.wait();
        });
    #[cfg(not(unix))]
    let _ = &mut child;
    Ok(())
}

fn migrate_legacy_audio(cfg: &mut AppConfig) {
    for p in &mut cfg.profiles {
        if p.settings.virtual_audio_device
            && !p.settings.virtual_speaker_device
            && !p.settings.virtual_mic_device
        {
            p.settings.virtual_speaker_device = true;
            p.settings.virtual_mic_device = true;
        }
    }
}

pub fn load_config() -> AppConfig {
    let Some(path) = config_path() else {
        return AppConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    let mut cfg: AppConfig = toml::from_str(&raw).unwrap_or_default();
    migrate_legacy_audio(&mut cfg);
    if cfg.profiles.is_empty() {
        cfg.profiles.push(NamedProfile {
            name: "Default".to_owned(),
            games: Vec::new(),
            settings: ControllerProfile::default(),
        });
    }
    if !cfg.profiles.iter().any(|p| p.name == cfg.active_profile) {
        cfg.active_profile = cfg.profiles[0].name.clone();
    }
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let Some(path) = config_path() else {
        return Err(CONFIG_DIR_UNAVAILABLE.to_owned());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_controllers_keep_their_profile() {
        let (a, b) = ([1, 2, 3, 4, 5, 6], [9; 6]);
        let mut cfg = AppConfig::default();
        let mut racing = cfg.profiles[0].clone();
        racing.name = "Racing".to_owned();
        racing.settings.lightbar_rgb = [1, 2, 3];
        cfg.profiles.push(racing);
        cfg.controller_profiles
            .insert(mac_key(a), "Racing".to_owned());
        assert_eq!(mac_key(a), "010203040506");
        assert_eq!(cfg.profile_name_for(a), "Racing");
        assert_eq!(cfg.profile_name_for(b), "Default");
        cfg.settings_mut_for(a).lightbar_rgb = [7, 7, 7];
        assert_eq!(cfg.settings_for(a).lightbar_rgb, [7, 7, 7]);
        assert_ne!(cfg.settings_for(b).lightbar_rgb, [7, 7, 7]);
        // A pin to a deleted profile falls back to the active one.
        cfg.profiles.retain(|p| p.name != "Racing");
        assert_eq!(cfg.pinned_profile(a), None);
        assert_eq!(cfg.profile_name_for(a), "Default");
        let back: AppConfig = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(back.controller_profiles.len(), 1);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn macos_config_home_resolution() {
        assert_eq!(
            macos_config_home(Some("/Users/u".into())),
            Some(PathBuf::from("/Users/u/Library/Application Support"))
        );
        assert_eq!(macos_config_home(Some("relative".into())), None);
        assert_eq!(macos_config_home(None), None);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn xdg_config_home_resolution() {
        assert_eq!(
            xdg_config_home(Some("/x/cfg".into()), Some("/home/u".into())),
            Some(PathBuf::from("/x/cfg"))
        );
        assert_eq!(
            xdg_config_home(Some("relative".into()), Some("/home/u".into())),
            Some(PathBuf::from("/home/u/.config"))
        );
        assert_eq!(
            xdg_config_home(None, Some("/home/u".into())),
            Some(PathBuf::from("/home/u/.config"))
        );
        assert_eq!(xdg_config_home(None, None), None);
    }
    use crate::emu::EmulationMode;
    use crate::engine::profile::{ButtonMap, RemappableButton, TriggerPreset};

    #[test]
    fn toml_config_round_trip() {
        let mut cfg = AppConfig {
            cloak_physical: true,
            ..Default::default()
        };
        let mut button_map = ButtonMap::default();
        button_map.swap(RemappableButton::Cross, RemappableButton::Circle);
        cfg.profiles.push(NamedProfile {
            name: "FPS".to_owned(),
            games: vec!["apex.exe".to_owned(), "r5apex.exe".to_owned()],
            settings: ControllerProfile {
                emulation: EmulationMode::Xbox360,
                right_trigger_preset: TriggerPreset::Weapon,
                button_map,
                ..Default::default()
            },
        });
        let raw = toml::to_string_pretty(&cfg).unwrap();
        let parsed: AppConfig = toml::from_str(&raw).unwrap();
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn legacy_single_linked_exe_becomes_one_game() {
        let raw = r#"
active_profile = "FPS"
cloak_physical = false
auto_switch_profiles = true

[[profiles]]
name = "FPS"
linked_exe = "apex.exe"

[profiles.settings]
"#;
        let parsed: AppConfig = toml::from_str(raw).unwrap();
        assert_eq!(parsed.profiles[0].games, vec!["apex.exe".to_owned()]);
        assert!(parsed.profiles[0].has_game("APEX.exe"));
    }

    #[test]
    fn legacy_toml_defaults_background_enabled() {
        let raw = r#"
active_profile = "Default"
cloak_physical = false
auto_switch_profiles = true
"#;
        let parsed: AppConfig = toml::from_str(raw).unwrap();
        assert!(parsed.work_in_background);
        assert!(!parsed.start_minimized);
        assert!(parsed.auto_check_updates);
        assert_eq!(parsed.theme_mode, ThemeMode::Dark);
        assert_eq!(parsed.theme_palette, ThemePalette::Graphite);
        assert_eq!(parsed.theme_accent, ThemeAccent::PaletteDefault);
        assert!(!parsed.reduce_motion);
    }

    #[test]
    fn default_profile_leaves_hardware_untouched() {
        let prof = ControllerProfile::default();
        assert!(!prof.override_triggers);
        assert!(!prof.override_lightbar);
    }

    #[test]
    fn legacy_virtual_audio_migrates_to_speaker_and_mic() {
        let mut cfg = AppConfig {
            profiles: vec![
                NamedProfile {
                    name: "LegacyOn".to_owned(),
                    games: Vec::new(),
                    settings: ControllerProfile {
                        virtual_audio_device: true,
                        ..Default::default()
                    },
                },
                NamedProfile {
                    name: "LegacyOff".to_owned(),
                    games: Vec::new(),
                    settings: ControllerProfile::default(),
                },
            ],
            ..Default::default()
        };
        migrate_legacy_audio(&mut cfg);
        assert!(cfg.profiles[0].settings.virtual_speaker_device);
        assert!(cfg.profiles[0].settings.virtual_mic_device);
        assert!(!cfg.profiles[1].settings.virtual_speaker_device);
        assert!(!cfg.profiles[1].settings.virtual_mic_device);
    }
}
