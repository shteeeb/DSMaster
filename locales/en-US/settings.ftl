# Settings page, appearance, startup/tray, notifications, drivers/permissions, integrations, and updates

settings-title = Settings

# Settings tabs
settings-tab-general = General
settings-tab-drivers = { $os ->
    [windows] Drivers
   *[linux] Permissions
}
settings-tab-integrations = Integrations
settings-tab-updates = Updates & data

# Language
settings-language-title = Language
settings-language-desc = Choose the display language for DSMaster
settings-language-system = System Default

# Theme & Appearance enums
enum-theme-dark = Dark
enum-theme-light = Light
enum-theme-system = System

enum-appear-auto-white = Auto (White)
enum-appear-auto-black = Auto (Black)
enum-appear-ds-white = DS White
enum-appear-ds-black = DS Black
enum-appear-edge-white = Edge White
enum-appear-edge-black = Edge Black

# Appearance card
settings-appearance-title = Appearance
settings-appearance-subtitle = Color palette, accent, OS theme following, and popup controller artwork
settings-appearance-mode = Appearance mode
settings-appearance-mode-desc = Switch between Dark, Light, or automatically follow your OS
settings-palette-title = Color palette
settings-palette-desc = Each card previews DSMaster in that palette.
settings-accent-title = Accent color
settings-accent-default-tip = Use { $palette }'s signature accent ({ $accent })
settings-accent-lightbar = Lightbar
settings-accent-lightbar-tip = Derive a contrast-safe accent from your active profile's lightbar color
settings-accent-desc-lightbar-active = Matching your active profile's lightbar color (contrast-adjusted)
settings-accent-desc-lightbar-fallback = Using palette default — enable a static or reactive lightbar color in Lighting
settings-accent-desc-default = Using the active palette's signature accent color
settings-accent-desc-custom = Applied across switches, sliders, active tabs, and focus rings
settings-popup-art-title = Popup controller artwork
settings-popup-art-desc = Auto detects DualSense vs Edge; pick White/Black or override manually
settings-reduce-motion-title = Reduce motion
settings-reduce-motion-desc = Disable control slides, card staggers, and subtle UI transitions

# Startup & tray card
settings-startup-title = Startup & tray
settings-no-tray-title = No system tray detected
settings-no-tray-body = Closing the window will quit DSMaster instead of hiding to the tray.
settings-work-bg-title = Work in background
settings-work-bg-desc = Keep running in the system tray when closing the window
settings-start-min-title = Start minimized
settings-start-min-desc = Launch silently into the system tray at startup
settings-sep-batt-title = Separate battery tray icon
settings-hide-to-tray = Hide to tray

# Drivers / Permissions tab
settings-drivers-recheck = Recheck
settings-drivers-finishing = Finishing…
settings-drivers-refreshing = Refreshing { $name } status…
settings-drivers-installing-title = { $os ->
    [windows] Installing driver
   *[linux] Setting up permissions
}
settings-drivers-action-rec = Action recommended
settings-drivers-not-supported = Not supported
settings-active-hw-title = Active hardware
settings-active-hw-desc = Controllers currently detected over USB or Bluetooth
settings-active-hw-none = None detected
settings-active-hw-multi = { $count } connected · { $model } ({ $transport })

# Notifications card
settings-notif-title = Notifications
settings-notif-test = Test popup
settings-notif-desktop-title = Desktop notifications
settings-notif-desktop-desc = Show notifications when controllers connect, disconnect, or run low
settings-notif-custom-title = Custom popup notifications
settings-notif-sound-title = Custom popup sound effect
settings-notif-sound-desc = Play the custom chime when the controller popup appears
settings-notif-vol-label = Popup chime volume
settings-notif-size-title = Custom popup size
settings-notif-size-desc = Current scale: { $scale }%
settings-notif-conn-title = Connect & disconnect alerts
settings-notif-conn-desc = Notify when a DualSense connects or disconnects
settings-notif-low-title = Low battery alerts
settings-notif-low-desc = Warn when battery drops to your low-battery threshold

# Integrations tab
settings-integrations-title = Integrations (CemuHook & DSX Mods)
settings-dsu-title = CemuHook / DSU server
settings-dsu-desc = Stream calibrated gyro, accel & touchpad to emulators (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Listening 127.0.0.1:{ $port } · 1 client
   *[other] Listening 127.0.0.1:{ $port } · { $clients } clients
}
settings-starting-on-port = Starting on :{ $port }
settings-dsx-title = DSX UDP mod server
settings-dsx-desc = Listen on DSX's UDP port (6969) so game mods can drive adaptive triggers & LEDs
settings-dsx-state-active = Mod override active
settings-dsx-state-waiting = Waiting for mods
settings-dsx-listening = Listening 127.0.0.1:{ $port } · { $state } ({ $packets } pkts)
settings-dsx-reset-btn = Reset mod override
settings-dsx-reset-notice = Cleared DSX mod override

# Updates & data tab
settings-updates-title = Updates
settings-updates-checking = Checking…
settings-updates-updating = Updating…
settings-updates-check-now = Check now
settings-updates-ready = DSMaster v{ $version } is ready
settings-updates-verified = Verified via GitHub Releases SHA-256 checksums.
settings-updates-auto-title = Check for updates on startup
settings-updates-auto-desc = Quietly check GitHub Releases for new DSMaster versions
settings-updates-installed-title = Installed version
settings-updates-installed-desc = Source: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Configuration & data
settings-config-subtitle = Profiles and app preferences are saved locally in TOML format
settings-config-open-folder = Open config folder
settings-config-open-failed = Failed to open folder: { $err }
settings-config-reload = Reload from disk
settings-config-reloaded = Configuration reloaded
settings-config-reset = Reset all settings
settings-config-reset-done = Settings reset to defaults

# Update status & phases
updater-available-notice = Update available: v{ $version }
updater-up-to-date = Up to date
updater-up-to-date-notice = DSMaster v{ $version } is up to date
updater-downloading = Downloading DSMaster v{ $version }…
updater-verifying = Verifying SHA-256 checksum for v{ $version }…
updater-extracting = Extracting DSMaster v{ $version }…
updater-failed = Update failed: { $err }
updater-phase-downloading = Downloading…
updater-phase-verifying = Verifying…
updater-phase-extracting = Extracting…
updater-phase-restarting = Restarting…
updater-phase-failed = Failed

updater-checking-releases = Checking GitHub Releases…
