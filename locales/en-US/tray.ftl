# System tray menus, tooltips, tray flyout, and toast popups

# Native tray menus
tray-quick-controls = Quick Controls…
tray-hide-to-tray = Hide to Tray
tray-hide-app = Hide DSMaster
tray-show-app = Show DSMaster
tray-open-app = Open DSMaster
tray-quit-app = Quit DSMaster
tray-mode-passthrough = Mode: Passthrough

# Tray tooltips
tray-tooltip-idle = DSMaster - { $mode } (Idle)
tray-tooltip-single = DSMaster - { $mode }{ $battery }
tray-tooltip-multi = DSMaster - { $mode }{ $battery } ({ $count } connected)
tray-tooltip-battery = {" · "}{ $percent }%
tray-tooltip-battery-charging = {" · "}{ $percent }% Charging

# Tray flyout
flyout-no-controller = No controller
flyout-connect-hint = Connect over USB or Bluetooth
flyout-battery-charging = { $percent }%, charging
flyout-output-section = OUTPUT
flyout-profile-label = Profile
flyout-use-active-profile = Use active profile

# Overlay toast popups
toast-connected = { $model } Connected
toast-disconnected = { $model } Disconnected
toast-low-battery = { $model } Low Battery
toast-low-battery-sub = Connect USB to charge

# OS desktop notifications
notif-body-discharging = { $transport } · Battery { $percent }%
notif-body-charging = { $transport } · Battery { $percent }% (Charging)
notif-body-full = { $transport } · Battery 100% (Full)
notif-body-error = { $transport } · Battery error
notif-low-battery-title = { $model } Low Battery ({ $percent }%)
notif-low-battery-body = Connect USB to charge your controller

toast-battery-level = Battery { $percent }%
toast-battery-charging = Charging · { $percent }%
toast-low-battery-sub-with-level = Connect USB to charge · { $percent }%
