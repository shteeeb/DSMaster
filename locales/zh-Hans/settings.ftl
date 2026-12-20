settings-title = 设置

settings-tab-general = 常规
settings-tab-drivers = { $os ->
    [windows] 驱动程序
   *[linux] 权限
}
settings-tab-integrations = 集成
settings-tab-updates = 更新与数据

settings-language-title = 语言
settings-language-desc = 选择 DSMaster 的显示语言
settings-language-system = 跟随系统

enum-theme-dark = 深色
enum-theme-light = 浅色
enum-theme-system = 跟随系统

enum-appear-auto-white = 自动（白色）
enum-appear-auto-black = 自动（黑色）
enum-appear-ds-white = DS 白色
enum-appear-ds-black = DS 黑色
enum-appear-edge-white = Edge 白色
enum-appear-edge-black = Edge 黑色

settings-appearance-title = 外观
settings-appearance-subtitle = 调整配色方案、强调色、系统主题跟随和通知中的手柄图片
settings-appearance-mode = 外观模式
settings-appearance-mode-desc = 切换深色、浅色或跟随系统
settings-palette-title = 配色方案
settings-palette-desc = 每张卡片都展示了 DSMaster 应用该配色后的效果。
settings-accent-title = 强调色
settings-accent-default-tip = 使用 { $palette } 的默认强调色（{ $accent }）
settings-accent-lightbar = 灯条
settings-accent-lightbar-tip = 取用当前配置方案的灯条颜色，并调整对比度
settings-accent-desc-lightbar-active = 与当前配置方案的灯条颜色一致，已调整对比度
settings-accent-desc-lightbar-fallback = 当前使用配色方案的默认值。请在“灯光”中开启静态或随输入变化的灯条颜色。
settings-accent-desc-default = 使用当前配色方案的默认强调色
settings-accent-desc-custom = 应用于开关、滑块、活动选项卡和焦点轮廓
settings-popup-art-title = 通知中的手柄图片
settings-popup-art-desc = 自动识别 DualSense 或 Edge。可以选择白色、黑色或手动指定型号。
settings-reduce-motion-title = 减少动态效果
settings-reduce-motion-desc = 关闭控件滑动、卡片依次出现和细微过渡等界面动画

settings-startup-title = 启动与系统托盘
settings-no-tray-title = 未检测到系统托盘
settings-no-tray-body = 关闭窗口时将退出 DSMaster。
settings-work-bg-title = 在后台运行
settings-work-bg-desc = 关闭窗口后继续在系统托盘中运行
settings-start-min-title = 启动时最小化
settings-start-min-desc = 启动时静默运行于系统托盘
settings-sep-batt-title = 单独显示电量图标
settings-hide-to-tray = 隐藏到系统托盘

settings-drivers-recheck = 重新检查
settings-drivers-finishing = 正在完成…
settings-drivers-refreshing = 正在刷新 { $name } 的状态…
settings-drivers-installing-title = { $os ->
    [windows] 正在安装驱动程序
   *[linux] 正在设置权限
}
settings-drivers-action-rec = 建议采取操作
settings-drivers-not-supported = 不支持
settings-active-hw-title = 已连接的硬件
settings-active-hw-desc = 当前通过 USB 或蓝牙检测到的手柄
settings-active-hw-none = 未检测到手柄
settings-active-hw-multi = 已连接 { $count } 个手柄 · { $model }（{ $transport }）

settings-notif-title = 通知
settings-notif-test = 测试通知
settings-notif-desktop-title = 桌面通知
settings-notif-desktop-desc = 在手柄连接、断开或电量不足时显示通知
settings-notif-custom-title = 自定义悬浮通知
settings-notif-sound-title = 自定义通知音效
settings-notif-sound-desc = 显示手柄通知时播放自定义提示音
settings-notif-vol-label = 提示音音量
settings-notif-size-title = 自定义通知大小
settings-notif-size-desc = 当前缩放比例：{ $scale }%
settings-notif-conn-title = 连接和断开通知
settings-notif-conn-desc = 在 DualSense 连接或断开时通知
settings-notif-low-title = 低电量提醒
settings-notif-low-desc = 当电量降到低电量阈值时发出警告

settings-integrations-title = 集成（CemuHook 和 DSX 模组）
settings-dsu-title = CemuHook / DSU 服务器
settings-dsu-desc = 向模拟器（Cemu、Dolphin、Ryujinx、RPCS3）传输经过校准的陀螺仪和加速度计数据以及触摸板数据
settings-dsu-listening = { $clients ->
    [one] 正在监听 127.0.0.1:{ $port } · 1 个客户端
   *[other] 正在监听 127.0.0.1:{ $port } · { $clients } 个客户端
}
settings-starting-on-port = 正在端口 { $port } 上启动
settings-dsx-title = DSX UDP 模组服务器
settings-dsx-desc = 监听 DSX 的 UDP 端口（6969），让游戏模组控制自适应扳机和指示灯
settings-dsx-state-active = 模组控制已启用
settings-dsx-state-waiting = 正在等待模组
settings-dsx-listening = 正在监听 127.0.0.1:{ $port } · { $state }（{ $packets } 个数据包）
settings-dsx-reset-btn = 取消模组控制
settings-dsx-reset-notice = 已取消 DSX 模组控制

settings-updates-title = 更新
settings-updates-checking = 正在检查…
settings-updates-updating = 正在更新…
settings-updates-check-now = 立即检查
settings-updates-ready = DSMaster v{ $version } 已准备就绪
settings-updates-verified = 已通过 GitHub Releases 发布的 SHA-256 校验值验证。
settings-updates-auto-title = 启动时检查更新
settings-updates-auto-desc = 在后台检查 GitHub Releases 是否有新版 DSMaster
settings-updates-installed-title = 已安装版本
settings-updates-installed-desc = 来源：GitHub Releases（tassak-dozu/DSMaster）

settings-config-title = 配置与数据
settings-config-subtitle = 配置方案和应用偏好以 TOML 格式保存在本地
settings-config-open-folder = 打开配置文件夹
settings-config-open-failed = 无法打开文件夹：{ $err }
settings-config-reload = 从磁盘重新加载
settings-config-reloaded = 已重新加载配置
settings-config-reset = 重置全部设置
settings-config-reset-done = 已恢复默认设置

updater-available-notice = 有可用更新：v{ $version }
updater-up-to-date = 已是最新版本
updater-up-to-date-notice = DSMaster v{ $version } 已是最新版本
updater-downloading = 正在下载 DSMaster v{ $version }…
updater-verifying = 正在验证 v{ $version } 的 SHA-256 校验值…
updater-extracting = 正在解压 DSMaster v{ $version }…
updater-failed = 更新失败：{ $err }
updater-phase-downloading = 正在下载…
updater-phase-verifying = 正在验证…
updater-phase-extracting = 正在解压…
updater-phase-restarting = 正在重启…
updater-phase-failed = 失败

updater-checking-releases = 正在检查 GitHub Releases…
