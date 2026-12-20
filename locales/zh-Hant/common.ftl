app-name = DSMaster

action-cancel = 取消
action-save = 儲存
action-close = 關閉
action-apply = 套用
action-reset = 重設
action-delete = 刪除
action-remove = 移除
action-add = 新增
action-browse = 瀏覽
action-open = 開啟
action-copy = 複製
action-copied = 已複製
action-done = 完成
action-confirm = 確認
action-enable = 啟用
action-disable = 停用
action-refresh = 重新整理
action-retry = 重試
action-dismiss = 關閉提示
action-dismiss-esc = 關閉提示（Esc）
action-disconnect = 中斷連線
action-later = 稍後
action-not-now = 暫不
action-import = 匯入

state-on = 開啟
state-off = 關閉
state-enabled = 已啟用
state-disabled = 已停用
state-auto = 自動
state-none = 無
state-default = 預設
state-active = 使用中
state-ready = 就緒
state-idle = 閒置
state-connected = 已連線
state-disconnected = 已中斷連線
state-unknown = 未知
state-charging = 充電中

emu-passthrough = 直接連線
emu-off = 關閉
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = 藍牙音訊
audio-route-bt-haptics = 藍牙觸覺回饋
audio-route-headset = 耳麥
audio-route-usb = USB 音訊
audio-route-idle = 閒置

platform-vds-missing-notice = { $os ->
    [windows] 未檢測到 usbip-win2。安裝 vadimgrn/usbip-win2 以使用虛擬 DualSense。
    [macos] macOS 不支持 DualSense 模擬。請使用直接連線模式。
   *[linux] 要模擬 DualShock 4 或 DualSense，請在設定 → 系統權限中組態虛擬 DualSense。
}

platform-vigem-missing-notice = { $os ->
    [windows] 未檢測到 ViGEmBus。請安裝 Nefarius ViGEmBus。
    [macos] macOS 不支持模擬控制器。請使用直接連線模式。
   *[linux] 要模擬 Xbox 360 控制器，請在設定 → 系統權限中組態虛擬控制器。
}

platform-vds-tooltip-ready = { $os ->
    [windows] 透過 usbip-win2 模擬 USB 版虛擬 DualSense
   *[linux] 模擬虛擬 DualSense
}

platform-vds-tooltip-missing = { $os ->
    [windows] 需要手動安裝 usbip-win2 驅動程式（vadimgrn/usbip-win2）
    [macos] macOS 不支持此功能。請使用直接連線模式。
   *[linux] 需要組態權限。請前往設定 → 系統權限。
}

platform-cloak-unavailable-notice = { $os ->
    [windows] 未安裝 HidHide 驅動程式
    [macos] macOS 不支持隱藏實體控制器
   *[linux] 隱藏控制器需要授權。請前往設定 → 系統權限。
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide 錯誤
   *[linux] 無法隱藏控制器
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide 已隱藏實體 DualSense。按一下取消隱藏。
   *[linux] 已對遊戲和應用隱藏實體 DualSense。按一下取消隱藏。
}

platform-cloak-tooltip-off = { $os ->
    [windows] 使用 HidHide 隱藏實體 DualSense，防止重複輸入
    [macos] macOS 不支持隱藏實體 DualSense
   *[linux] 對遊戲隱藏實體 DualSense，防止重複輸入
}

platform-audio-device-card-title = { $os ->
    [windows] Windows 音訊裝置（喇叭和麥克風）
    [macos] 系統音訊裝置（CoreAudio）
   *[linux] 系統音訊裝置（PipeWire 或 PulseAudio）
}

platform-audio-device-requirement = { $os ->
    [windows] 需要 usbip-win2 驅動程式來註冊虛擬 Windows 音訊端點。
    [macos] macOS 需要 CoreAudio HAL 外掛程式才能建立虛擬系統音訊端點。
   *[linux] 建立 DualSense 音訊裝置需要裝置權限。
}

platform-usb-mic-note = { $os ->
    [windows] 透過 USB 連線時，控制器的麥克風用作普通 USB 麥克風。在 Windows 聲音設定或應用程式中將輸入設為「DualSense Wireless Controller」。上方的音量計顯示的是藍牙麥克風信號。
    [macos] 要透過 USB 使用控制器麥克風，請在系統設定 → 聲音或應用程式中選擇「DualSense Wireless Controller」作為輸入裝置。
   *[linux] 要透過 USB 使用控制器麥克風，請在聲音設定或應用程式中選擇「DualSense Wireless Controller」作為輸入裝置。
}

platform-open-driver-settings = { $os ->
    [windows] 開啟驅動程式設定
   *[linux] 開啟權限設定
}

platform-audio-cloak-warning = { $os ->
    [windows] 使用虛擬控制器並啟用 HidHide 隱藏，避免使用藍牙麥克風時觸發 Steam 中的意外輸入。
    [macos] 透過 USB 連線，然後在 macOS 聲音設定中直接使用 DualSense 麥克風。
   *[linux] 使用虛擬控制器並隱藏實體控制器，避免使用藍牙麥克風時產生重複輸入。Steam Input 可能仍可看到實體控制器。
}

platform-audio-speaker-desc = { $os ->
    [windows] 在 Windows 聲音設定中註冊喇叭端點
    [macos] 虛擬喇叭端點（macOS 需要 CoreAudio HAL 外掛程式）
   *[linux] 在 PipeWire 或 PulseAudio 中建立 DualSense 喇叭輸出
}

platform-audio-mic-desc = { $os ->
    [windows] 在 Windows 聲音設定中註冊麥克風端點
    [macos] 虛擬麥克風端點（macOS 需要 CoreAudio HAL 外掛程式）
   *[linux] 在 PipeWire 或 PulseAudio 中建立 DualSense 麥克風輸入
}

platform-sys-mic-badge = { $os ->
    [windows] Windows 麥克風
    [macos] Mac 麥克風
   *[linux] 系統麥克風
}

platform-sys-mic-toggle-title = { $os ->
    [windows] 控制器靜音鍵控制 Windows 麥克風
   *[linux] 控制器靜音鍵控制系統麥克風
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] 切換 Windows 預設麥克風的靜音狀態，並同步橙色指示燈。啟用後不能自訂靜音鍵。
    [macos] 切換預設 CoreAudio 麥克風的靜音狀態，並同步橙色指示燈。啟用後不能自訂靜音鍵。
   *[linux] 切換預設 PipeWire 或 PulseAudio 麥克風的靜音狀態，並同步橙色指示燈。啟用後不能自訂靜音鍵。
}

platform-sys-mic-locked-info = { $os ->
    [windows] 靜音鍵正在控制 Windows 麥克風。要自訂靜音鍵的配置或快速鍵，請關閉上方的「控制器靜音鍵控制 Windows 麥克風」。
   *[linux] 靜音鍵正在控制系統麥克風。要自訂靜音鍵的配置或快速鍵，請關閉上方的「控制器靜音鍵控制系統麥克風」。
}

platform-hotkey-record-prompt = { $os ->
    [windows] 按任意鍵…（Esc 取消）
   *[linux] 在此視窗中按任意鍵…（Esc 取消）
}

platform-macro-step-record-prompt = { $os ->
    [windows] 按下此步驟的按鍵…（Esc 取消）
   *[linux] 在此視窗中按下此步驟的按鍵…（Esc 取消）
}

platform-separate-battery-tray-desc = { $os ->
    [windows] 僅在控制器連線時單獨顯示系統匣電量圖示。固定圖示一次後，中斷連線控制器時會自動隱藏。
    [macos] 僅在控制器連線時在選單欄中單獨顯示電量圖示。
   *[linux] 僅在控制器連線時在系統匣中單獨顯示電量圖示。
}

platform-run-at-startup-title = { $os ->
    [windows] 隨 Windows 啟動
   *[linux] 登入時啟動
}

platform-run-at-startup-desc = { $os ->
    [windows] 登入 Windows 時自動啟動 DSMaster
    [macos] 登入 macOS 時自動啟動 DSMaster
   *[linux] 登入時自動啟動 DSMaster
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] 啟動註冊表錯誤
    [macos] 登入項錯誤
   *[linux] 自動啟動錯誤
}

platform-drivers-card-title = { $os ->
    [windows] 系統驅動程式
   *[linux] 系統權限
}

platform-settings-subtitle = { $os ->
    [windows] 應用程式啟動、通知、整合、系統驅動程式與本機組態
   *[linux] 應用程式啟動、通知、整合、系統權限與本機組態
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] 輔助使用
   *[linux] 虛擬控制器
}

platform-vigem-row-desc = { $os ->
    [windows] 模擬虛擬 Xbox 360 和 DualShock 4 控制器
    [macos] 透過控制器按鍵配置傳送滑鼠、鍵盤和媒體鍵輸入時需要此權限
   *[linux] 讓 DSMaster 模擬 Xbox 360 控制器、滑鼠和鍵盤
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] 輸入監控
   *[linux] 控制器存取權限
}

platform-hidhide-row-desc = { $os ->
    [windows] 隱藏實體 DualSense 以避免重複輸入
    [macos] 透過 USB 和藍牙讀取 DualSense 輸入時需要此權限
   *[linux] 允許 DSMaster 讀取 DualSense 並對遊戲隱藏控制器，以避免重複輸入
}

platform-hidhide-row-desc-arm64 = 隱藏實體 DualSense 以避免重複輸入 · ARM64 需手動安裝（打開指南）

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] 虛擬控制器與控制器隱藏
   *[linux] 虛擬 DualSense
}

platform-vds-row-desc = { $os ->
    [windows] 用於模擬 DualSense 的虛擬 USB 主機 · 遇到嚴格的反作弊系統時請使用直接連線
    [macos] macOS 不支援 Xbox 360、DS4 和 DualSense 模擬或隱藏控制器。請使用直接連線模式。
   *[linux] 允許模擬 DualShock 4 或 DualSense 控制器 · 遇到嚴格的反作弊系統時請使用直接連線
}

platform-driver-install-button = { $os ->
    [windows] 安裝
    [macos] 開啟系統設定
   *[linux] 設定權限
}

platform-driver-status-ok = { $os ->
    [windows] 已安裝
    [macos] 已授權
   *[linux] 就緒
}

platform-driver-status-missing = { $os ->
    [windows] 未安裝
    [macos] 未授權
   *[linux] 無存取權限
}

platform-driver-phase-downloading = { $os ->
    [windows] 正在下載…
    [macos] 正在打開…
   *[linux] 正在準備…
}

platform-driver-phase-running = { $os ->
    [windows] 正在安裝…
    [macos] 正在打開…
   *[linux] 正在授權…
}

platform-drivers-missing-hint = { $os ->
    [windows] 按一下缺少的驅動程式旁的「安裝」，即可執行官方安裝程式
    [macos] 開啟「系統設定」，授予 DSMaster「輸入監控」和「輔助使用」權限
   *[linux] 設定權限以讓 DSMaster 存取控制器。系統只會要求輸入一次密碼。
}

platform-drivers-refreshed-notice = { $os ->
    [windows] 驅動程式狀態已刷新
   *[linux] 權限狀態已刷新
}

platform-custom-popup-desc = { $os ->
    [windows] 使用 DSMaster 的懸浮控制器通知替代 Windows 預設通知
    [macos] 顯示控制器狀態通知，可選擇播放提示音
   *[linux] 使用 DSMaster 的懸浮控制器通知替代標準桌面通知
}

platform-driver-install-started = { $os ->
    [windows] 正在下載 { $name } 安裝程式…
    [macos] 正在打開系統設定…
   *[linux] 正在準備設定裝置權限…
}

platform-driver-install-running = { $os ->
    [windows] 正在運行 { $name } 安裝程式…
    [macos] 正在打開系統設定中的「隱私權與安全性」…
   *[linux] 正在等待你輸入密碼…
}

platform-driver-installed-restart = { $os ->
    [windows] 已安裝 { $name }。重新啟動 DSMaster 以啟用 Xbox 360 或 DS4 模擬。
    [macos] 已打開系統設定。請授予權限，並在系統提示時重新啟動 DSMaster。
   *[linux] 權限已就緒。重新連線控制器以套用權限。
}

platform-driver-installed = { $os ->
    [windows] 已安裝 { $name }
    [macos] 已打開系統設定。請授予權限，並在系統提示時重新啟動 DSMaster。
   *[linux] 權限已就緒。重新連線控制器以套用權限。
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } 安裝程式已關閉。請重新檢查，或在系統提示時重新啟動。
    [macos] 已打開系統設定。請為 DSMaster 授予輸入監控和輔助使用權限。
   *[linux] 設定已完成，但訪問權限尚未生效。請重新連線控制器或結束並重新登入，然後再次檢查。
}

platform-driver-install-failed = { $os ->
    [windows] { $name } 安裝失敗：{ $err }
   *[linux] 權限設定失敗：{ $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] 正在下載 { $name } 的官方安裝程式…
    [macos] 正在打開系統設定…
   *[linux] 正在準備設定權限…
}

platform-driver-footer-running = { $os ->
    [windows] 完成 { $name } 安裝程式中的操作以繼續
    [macos] 請在系統設定 → 隱私權與安全性中啟用 DSMaster
   *[linux] 在對話框中輸入密碼以完成設定
}

action-select = 選擇…
notice-tray-unavailable-minimized = 未偵測到系統匣，已將視窗最小化。
notice-reset-to-default = 已恢復預設值
