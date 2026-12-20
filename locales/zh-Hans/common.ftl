app-name = DSMaster

action-cancel = 取消
action-save = 保存
action-close = 关闭
action-apply = 应用
action-reset = 重置
action-delete = 删除
action-remove = 移除
action-add = 添加
action-browse = 浏览
action-open = 打开
action-copy = 复制
action-copied = 已复制
action-done = 完成
action-confirm = 确认
action-enable = 启用
action-disable = 禁用
action-refresh = 刷新
action-retry = 重试
action-dismiss = 关闭提示
action-dismiss-esc = 关闭提示（Esc）
action-disconnect = 断开连接
action-later = 稍后
action-not-now = 暂不
action-import = 导入

state-on = 开启
state-off = 关闭
state-enabled = 已启用
state-disabled = 已禁用
state-auto = 自动
state-none = 无
state-default = 默认
state-active = 已激活
state-ready = 就绪
state-idle = 空闲
state-connected = 已连接
state-disconnected = 已断开
state-unknown = 未知
state-charging = 正在充电

emu-passthrough = 直通
emu-off = 关闭
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = 蓝牙音频
audio-route-bt-haptics = 蓝牙触觉反馈
audio-route-headset = 耳麦
audio-route-usb = USB 音频
audio-route-idle = 空闲

platform-vds-missing-notice = { $os ->
    [windows] 未检测到 usbip-win2。安装 vadimgrn/usbip-win2 以使用虚拟 DualSense。
    [macos] macOS 不支持 DualSense 模拟。请使用直通模式。
   *[linux] 要模拟 DualShock 4 或 DualSense，请在设置 → 系统权限中配置虚拟 DualSense。
}

platform-vigem-missing-notice = { $os ->
    [windows] 未检测到 ViGEmBus。请安装 Nefarius ViGEmBus。
    [macos] macOS 不支持模拟手柄。请使用直通模式。
   *[linux] 要模拟 Xbox 360 手柄，请在设置 → 系统权限中配置虚拟手柄。
}

platform-vds-tooltip-ready = { $os ->
    [windows] 通过 usbip-win2 模拟 USB 版虚拟 DualSense
   *[linux] 模拟虚拟 DualSense
}

platform-vds-tooltip-missing = { $os ->
    [windows] 需要手动安装 usbip-win2 驱动程序（vadimgrn/usbip-win2）
    [macos] macOS 不支持此功能。请使用直通模式。
   *[linux] 需要配置权限。请前往设置 → 系统权限。
}

platform-cloak-unavailable-notice = { $os ->
    [windows] 未安装 HidHide 驱动程序
    [macos] macOS 不支持隐藏实体手柄
   *[linux] 隐藏手柄需要授权。请前往设置 → 系统权限。
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide 错误
   *[linux] 无法隐藏手柄
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide 已隐藏实体 DualSense。点击取消隐藏。
   *[linux] 已对游戏和应用隐藏实体 DualSense。点击取消隐藏。
}

platform-cloak-tooltip-off = { $os ->
    [windows] 使用 HidHide 隐藏实体 DualSense，防止重复输入
    [macos] macOS 不支持隐藏实体 DualSense
   *[linux] 对游戏隐藏实体 DualSense，防止重复输入
}

platform-audio-device-card-title = { $os ->
    [windows] Windows 音频设备（扬声器和麦克风）
    [macos] 系统音频设备（CoreAudio）
   *[linux] 系统音频设备（PipeWire 或 PulseAudio）
}

platform-audio-device-requirement = { $os ->
    [windows] 需要 usbip-win2 驱动程序来注册虚拟 Windows 音频端点。
    [macos] macOS 需要 CoreAudio HAL 插件才能创建虚拟系统音频端点。
   *[linux] 创建 DualSense 音频设备需要设备权限。
}

platform-usb-mic-note = { $os ->
    [windows] 通过 USB 连接时，手柄的麦克风用作普通 USB 麦克风。在 Windows 声音设置或应用中将输入设为“DualSense Wireless Controller”。上方的音量表显示的是蓝牙麦克风信号。
    [macos] 要通过 USB 使用手柄麦克风，请在系统设置 → 声音或应用中选择“DualSense Wireless Controller”作为输入设备。
   *[linux] 要通过 USB 使用手柄麦克风，请在声音设置或应用中选择“DualSense Wireless Controller”作为输入设备。
}

platform-open-driver-settings = { $os ->
    [windows] 打开驱动程序设置
   *[linux] 打开权限设置
}

platform-audio-cloak-warning = { $os ->
    [windows] 使用虚拟手柄并启用 HidHide 隐藏，避免使用蓝牙麦克风时触发 Steam 中的意外输入。
    [macos] 通过 USB 连接，然后在 macOS 声音设置中直接使用 DualSense 麦克风。
   *[linux] 使用虚拟手柄并隐藏实体手柄，避免使用蓝牙麦克风时产生重复输入。Steam Input 可能仍可看到实体手柄。
}

platform-audio-speaker-desc = { $os ->
    [windows] 在 Windows 声音设置中注册扬声器端点
    [macos] 虚拟扬声器端点（macOS 需要 CoreAudio HAL 插件）
   *[linux] 在 PipeWire 或 PulseAudio 中创建 DualSense 扬声器输出
}

platform-audio-mic-desc = { $os ->
    [windows] 在 Windows 声音设置中注册麦克风端点
    [macos] 虚拟麦克风端点（macOS 需要 CoreAudio HAL 插件）
   *[linux] 在 PipeWire 或 PulseAudio 中创建 DualSense 麦克风输入
}

platform-sys-mic-badge = { $os ->
    [windows] Windows 麦克风
    [macos] Mac 麦克风
   *[linux] 系统麦克风
}

platform-sys-mic-toggle-title = { $os ->
    [windows] 手柄静音键控制 Windows 麦克风
   *[linux] 手柄静音键控制系统麦克风
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] 切换 Windows 默认麦克风的静音状态，并同步橙色指示灯。启用后不能自定义静音键。
    [macos] 切换默认 CoreAudio 麦克风的静音状态，并同步橙色指示灯。启用后不能自定义静音键。
   *[linux] 切换默认 PipeWire 或 PulseAudio 麦克风的静音状态，并同步橙色指示灯。启用后不能自定义静音键。
}

platform-sys-mic-locked-info = { $os ->
    [windows] 静音键正在控制 Windows 麦克风。要自定义静音键的映射或快捷键，请关闭上方的“手柄静音键控制 Windows 麦克风”。
   *[linux] 静音键正在控制系统麦克风。要自定义静音键的映射或快捷键，请关闭上方的“手柄静音键控制系统麦克风”。
}

platform-hotkey-record-prompt = { $os ->
    [windows] 按任意键…（Esc 取消）
   *[linux] 在此窗口中按任意键…（Esc 取消）
}

platform-macro-step-record-prompt = { $os ->
    [windows] 按下此步骤的按键…（Esc 取消）
   *[linux] 在此窗口中按下此步骤的按键…（Esc 取消）
}

platform-separate-battery-tray-desc = { $os ->
    [windows] 仅在手柄连接时单独显示托盘电量图标。固定图标一次后，断开手柄时会自动隐藏。
    [macos] 仅在手柄连接时在菜单栏中单独显示电量图标。
   *[linux] 仅在手柄连接时在系统托盘中单独显示电量图标。
}

platform-run-at-startup-title = { $os ->
    [windows] 随 Windows 启动
   *[linux] 登录时启动
}

platform-run-at-startup-desc = { $os ->
    [windows] 登录 Windows 时自动启动 DSMaster
    [macos] 登录 macOS 时自动启动 DSMaster
   *[linux] 登录时自动启动 DSMaster
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] 启动注册表错误
    [macos] 登录项错误
   *[linux] 自动启动错误
}

platform-drivers-card-title = { $os ->
    [windows] 系统驱动程序
   *[linux] 系统权限
}

platform-settings-subtitle = { $os ->
    [windows] 应用启动、通知、集成、系统驱动程序和本地配置
   *[linux] 应用启动、通知、集成、系统权限和本地配置
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] 辅助功能
   *[linux] 虚拟手柄
}

platform-vigem-row-desc = { $os ->
    [windows] 模拟虚拟 Xbox 360 和 DualShock 4 手柄
    [macos] 使用手柄映射发送鼠标、键盘和媒体按键输入时需要此权限
   *[linux] 让 DSMaster 模拟 Xbox 360 手柄、鼠标和键盘
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] 输入监控
   *[linux] 手柄访问权限
}

platform-hidhide-row-desc = { $os ->
    [windows] 隐藏实体 DualSense 以防止重复输入
    [macos] 通过 USB 和蓝牙读取 DualSense 输入时需要此权限
   *[linux] 允许 DSMaster 读取 DualSense 并对游戏隐藏手柄以防止重复输入
}

platform-hidhide-row-desc-arm64 = 隐藏实体 DualSense 以避免重复输入 · ARM64 需手动安装（打开指南）

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] 虚拟手柄与手柄隐藏
   *[linux] 虚拟 DualSense
}

platform-vds-row-desc = { $os ->
    [windows] 用于模拟 DualSense 的虚拟 USB 主机 · 遇到严格的反作弊系统时请使用直通模式
    [macos] macOS 不支持 Xbox 360、DS4 或 DualSense 模拟和手柄隐藏。请使用直通模式。
   *[linux] 允许模拟 DualShock 4 或 DualSense 手柄 · 遇到严格的反作弊系统时请使用直通模式
}

platform-driver-install-button = { $os ->
    [windows] 安装
    [macos] 打开系统设置
   *[linux] 设置权限
}

platform-driver-status-ok = { $os ->
    [windows] 已安装
    [macos] 已授权
   *[linux] 就绪
}

platform-driver-status-missing = { $os ->
    [windows] 未安装
    [macos] 未授权
   *[linux] 无访问权限
}

platform-driver-phase-downloading = { $os ->
    [windows] 正在下载…
    [macos] 正在打开…
   *[linux] 正在准备…
}

platform-driver-phase-running = { $os ->
    [windows] 正在安装…
    [macos] 正在打开…
   *[linux] 正在授权…
}

platform-drivers-missing-hint = { $os ->
    [windows] 点按未安装驱动程序旁的“安装”以运行官方安装程序
    [macos] 打开系统设置，为 DSMaster 授予“输入监控”和“辅助功能”权限
   *[linux] 设置权限以允许 DSMaster 访问手柄。系统只要求输入一次密码。
}

platform-drivers-refreshed-notice = { $os ->
    [windows] 驱动程序状态已刷新
   *[linux] 权限状态已刷新
}

platform-custom-popup-desc = { $os ->
    [windows] 使用 DSMaster 的悬浮手柄通知替代 Windows 默认通知
    [macos] 显示手柄状态通知，可选择播放提示音
   *[linux] 使用 DSMaster 的悬浮手柄通知替代标准桌面通知
}

platform-driver-install-started = { $os ->
    [windows] 正在下载 { $name } 安装程序…
    [macos] 正在打开系统设置…
   *[linux] 正在准备设置设备权限…
}

platform-driver-install-running = { $os ->
    [windows] 正在运行 { $name } 安装程序…
    [macos] 正在打开系统设置中的“隐私与安全性”…
   *[linux] 正在等待你输入密码…
}

platform-driver-installed-restart = { $os ->
    [windows] 已安装 { $name }。重启 DSMaster 以启用 Xbox 360 或 DS4 模拟。
    [macos] 已打开系统设置。请授予权限，并在系统提示时重启 DSMaster。
   *[linux] 权限已就绪。重新连接手柄以应用权限。
}

platform-driver-installed = { $os ->
    [windows] 已安装 { $name }
    [macos] 已打开系统设置。请授予权限，并在系统提示时重启 DSMaster。
   *[linux] 权限已就绪。重新连接手柄以应用权限。
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } 安装程序已关闭。请重新检查，或在系统提示时重启。
    [macos] 已打开系统设置。请为 DSMaster 授予输入监控和辅助功能权限。
   *[linux] 设置已完成，但访问权限尚未生效。请重新连接手柄或退出并重新登录，然后再次检查。
}

platform-driver-install-failed = { $os ->
    [windows] { $name } 安装失败：{ $err }
   *[linux] 权限设置失败：{ $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] 正在下载 { $name } 的官方安装程序…
    [macos] 正在打开系统设置…
   *[linux] 正在准备配置权限…
}

platform-driver-footer-running = { $os ->
    [windows] 完成 { $name } 安装程序中的操作以继续
    [macos] 请在系统设置 → 隐私与安全性中启用 DSMaster
   *[linux] 在提示框中输入密码以完成设置
}

action-select = 选择…
notice-tray-unavailable-minimized = 未检测到系统托盘，窗口已最小化。
notice-reset-to-default = 已恢复默认值
