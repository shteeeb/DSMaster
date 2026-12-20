# Common shared strings, emulation modes, units, and OS-specific notices

app-name = DSMaster

# Common actions
action-cancel = Cancel
action-save = Save
action-close = Close
action-apply = Apply
action-reset = Reset
action-delete = Delete
action-remove = Remove
action-add = Add
action-browse = Browse
action-open = Open
action-copy = Copy
action-copied = Copied
action-done = Done
action-confirm = Confirm
action-enable = Enable
action-disable = Disable
action-refresh = Refresh
action-retry = Retry
action-dismiss = Dismiss
action-dismiss-esc = Dismiss (Esc)
action-disconnect = Disconnect
action-later = Later
action-not-now = Not now
action-import = Import

# Common states
state-on = On
state-off = Off
state-enabled = Enabled
state-disabled = Disabled
state-auto = Auto
state-none = None
state-default = Default
state-active = Active
state-ready = Ready
state-idle = Idle
state-connected = Connected
state-disconnected = Disconnected
state-unknown = Unknown
state-charging = Charging

# Emulation modes
emu-passthrough = Passthrough
emu-off = Off
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

# Audio routes
audio-route-bt-audio = BT Audio
audio-route-bt-haptics = BT Haptics
audio-route-headset = Headset
audio-route-usb = USB Audio
audio-route-idle = Idle

# Platform-specific notices & labels ($os: windows | linux | macos)
platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 not detected — install vadimgrn/usbip-win2 for Virtual DualSense
    [macos] Virtual DualSense emulation is unavailable on macOS — use Passthrough mode
   *[linux] To emulate a DualShock 4 or DualSense, set up Virtual DualSense in Settings → System permissions
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus not detected — install Nefarius ViGEmBus
    [macos] Virtual controller emulation is unavailable on macOS — use Passthrough mode
   *[linux] To emulate an Xbox 360 controller, set up Virtual controllers in Settings → System permissions
}

platform-vds-tooltip-ready = { $os ->
    [windows] Emulate a virtual USB DualSense via usbip-win2
   *[linux] Emulate a virtual DualSense
}

platform-vds-tooltip-missing = { $os ->
    [windows] Requires user-installed usbip-win2 driver (vadimgrn/usbip-win2)
    [macos] Unavailable on macOS — use Passthrough mode
   *[linux] Needs permission setup — see Settings → System permissions
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide driver is not installed
    [macos] Hiding the physical controller is not supported on macOS
   *[linux] Hiding the controller needs permission setup — open Settings → System permissions
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide error
   *[linux] Could not hide the controller
}

platform-cloak-tooltip-on = { $os ->
    [windows] Physical DualSense hidden via HidHide — click to uncloak
   *[linux] Physical DualSense hidden from games and apps — click to uncloak
}

platform-cloak-tooltip-off = { $os ->
    [windows] Hide physical DualSense via HidHide to prevent double input
    [macos] Hiding the physical DualSense is not supported on macOS
   *[linux] Hide the physical DualSense from games to prevent double input
}

platform-audio-device-card-title = { $os ->
    [windows] Windows audio device (Speaker & Mic)
    [macos] System audio device (CoreAudio)
   *[linux] System audio device (PipeWire / PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] usbip-win2 driver is required to register virtual Windows audio endpoints.
    [macos] Virtual system audio endpoints are not supported on macOS without a CoreAudio HAL plug-in.
   *[linux] Device permissions are required to create the DualSense audio devices.
}

platform-usb-mic-note = { $os ->
    [windows] Connected over USB: the controller's microphone is a regular USB microphone. Select "DualSense Wireless Controller" as the input in Windows Sound settings or your app. The meter above shows the Bluetooth microphone.
    [macos] To use the controller's microphone over USB, select "DualSense Wireless Controller" as the input device in System Settings → Sound or your app.
   *[linux] To use the controller's microphone over USB, select "DualSense Wireless Controller" as the input device in your sound settings or app.
}

platform-open-driver-settings = { $os ->
    [windows] Open driver settings
   *[linux] Open permission settings
}

platform-audio-cloak-warning = { $os ->
    [windows] Enable HidHide cloaking (with a virtual controller) to activate the Bluetooth microphone without triggering Steam ghost inputs.
    [macos] Connect over USB to use the DualSense microphone directly in macOS Sound settings.
   *[linux] Enable cloaking (with a virtual controller) to activate the Bluetooth microphone without duplicate game input. Steam Input may still see the controller.
}

platform-audio-speaker-desc = { $os ->
    [windows] Registers Speakers endpoint in Windows Sound
    [macos] Virtual speaker endpoint (requires a CoreAudio HAL plug-in on macOS)
   *[linux] Creates a DualSense speaker output in PipeWire / PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Registers Microphone endpoint in Windows Sound
    [macos] Virtual microphone endpoint (requires a CoreAudio HAL plug-in on macOS)
   *[linux] Creates a DualSense microphone input in PipeWire / PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Win Mic
    [macos] Mac Mic
   *[linux] Sys Mic
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Mic button controls Windows mic
   *[linux] Mic button controls system mic
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Toggle default Windows microphone mute & sync the orange Mic LED (disables custom Mic Mute remap)
    [macos] Toggle the default macOS CoreAudio microphone mute & sync the orange Mic LED (disables custom Mic Mute remap)
   *[linux] Toggle the default PipeWire / PulseAudio microphone mute & sync the orange Mic LED (disables custom Mic Mute remap)
}

platform-sys-mic-locked-info = { $os ->
    [windows] Mic Mute is currently controlling your Windows microphone — turn off "Mic button controls Windows mic" above to customize its remap or hotkey
   *[linux] Mic Mute is currently controlling your system microphone — turn off "Mic button controls system mic" above to customize its remap or hotkey
}

platform-hotkey-record-prompt = { $os ->
    [windows] Press any key… (Esc cancels)
   *[linux] Press any key in this window… (Esc cancels)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Press step key… (Esc cancels)
   *[linux] Press step key in this window… (Esc cancels)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Show the live battery as a separate tray icon only while a controller is connected (pin it once to auto-hide when disconnected)
    [macos] Show the live battery as a separate menu bar icon only while a controller is connected
   *[linux] Show the live battery as a separate tray icon only while a controller is connected
}

platform-run-at-startup-title = { $os ->
    [windows] Launch at Windows startup
   *[linux] Launch at login
}

platform-run-at-startup-desc = { $os ->
    [windows] Start DSMaster automatically when signing in to Windows
    [macos] Start DSMaster automatically when you log in to macOS
   *[linux] Start DSMaster automatically when you log in
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Startup registry error
    [macos] Login item error
   *[linux] Autostart error
}

platform-drivers-card-title = { $os ->
    [windows] System drivers
   *[linux] System permissions
}

platform-settings-subtitle = { $os ->
    [windows] Application startup, notifications, integrations, system drivers, and local configuration
   *[linux] Application startup, notifications, integrations, system permissions, and local configuration
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Accessibility
   *[linux] Virtual controllers
}

platform-vigem-row-desc = { $os ->
    [windows] Emulates virtual Xbox 360 and DualShock 4 controllers
    [macos] Required for mouse, keyboard, and media-key injection from controller remaps
   *[linux] Lets DSMaster emulate an Xbox 360 controller, mouse and keyboard
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Input Monitoring
   *[linux] Controller access
}

platform-hidhide-row-desc = { $os ->
    [windows] Cloaks the physical DualSense to prevent double input
    [macos] Required to read DualSense input reports over USB and Bluetooth
   *[linux] Lets DSMaster read the DualSense and hide it from games to prevent double input
}

platform-hidhide-row-desc-arm64 = Cloaks the physical DualSense to prevent double input · manual ARM64 install (opens guide)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Virtual controllers & cloaking
   *[linux] Virtual DualSense
}

platform-vds-row-desc = { $os ->
    [windows] Virtual USB host for DualSense emulation · use Passthrough for strict anti-cheat
    [macos] Virtual Xbox 360 / DS4 / DualSense emulation and cloaking are unavailable on macOS — use native Passthrough mode
   *[linux] Lets DSMaster emulate a DualShock 4 or DualSense · use Passthrough for strict anti-cheat
}

platform-driver-install-button = { $os ->
    [windows] Install
    [macos] Open System Settings
   *[linux] Set up permissions
}

platform-driver-status-ok = { $os ->
    [windows] Installed
    [macos] Granted
   *[linux] Ready
}

platform-driver-status-missing = { $os ->
    [windows] Missing
    [macos] Not granted
   *[linux] No access
}

platform-driver-phase-downloading = { $os ->
    [windows] Downloading…
    [macos] Opening…
   *[linux] Preparing…
}

platform-driver-phase-running = { $os ->
    [windows] Installing…
    [macos] Opening…
   *[linux] Authorizing…
}

platform-drivers-missing-hint = { $os ->
    [windows] Click Install on any missing driver to run its official installer
    [macos] Click Open System Settings to grant Input Monitoring and Accessibility permissions
   *[linux] Click Set up permissions to give DSMaster access to your controller (asks for your password once)
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Driver status refreshed
   *[linux] Permission status refreshed
}

platform-custom-popup-desc = { $os ->
    [windows] Use the modern controller overlay popup instead of default Windows notifications
    [macos] Show controller status notifications with optional chime
   *[linux] Use the modern controller overlay popup instead of standard desktop notifications
}

platform-driver-install-started = { $os ->
    [windows] Downloading { $name } installer...
    [macos] Opening System Settings...
   *[linux] Preparing device permission setup...
}

platform-driver-install-running = { $os ->
    [windows] Running { $name } installer...
    [macos] Opening Privacy & Security in System Settings...
   *[linux] Waiting for your password...
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } installed — restart DSMaster to enable Xbox 360 / DS4
    [macos] System Settings opened. Grant permission and restart DSMaster if prompted.
   *[linux] Permissions are ready. Reconnect your controller to apply them.
}

platform-driver-installed = { $os ->
    [windows] { $name } installed
    [macos] System Settings opened. Grant permission and restart DSMaster if prompted.
   *[linux] Permissions are ready. Reconnect your controller to apply them.
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } installer closed — click Recheck or reboot if prompted
    [macos] System Settings opened — grant Input Monitoring / Accessibility for DSMaster
   *[linux] Setup finished, but access is not active yet — reconnect the controller (or log out and back in), then click Recheck
}

platform-driver-install-failed = { $os ->
    [windows] { $name } install failed: { $err }
   *[linux] Permission setup failed: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Downloading official { $name } installer...
    [macos] Opening System Settings...
   *[linux] Preparing permission setup...
}

platform-driver-footer-running = { $os ->
    [windows] Complete the { $name } installer window to continue
    [macos] Enable DSMaster in System Settings → Privacy & Security
   *[linux] Enter your password in the prompt to finish setup
}

action-select = Select…
notice-tray-unavailable-minimized = No system tray detected — window minimized instead
notice-reset-to-default = Reset to default
