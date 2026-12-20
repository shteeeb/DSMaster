settings-title = 設定

settings-tab-general = 一般
settings-tab-drivers = { $os ->
    [windows] 驅動程式
   *[linux] 權限
}
settings-tab-integrations = 整合
settings-tab-updates = 更新與資料

settings-language-title = 語言
settings-language-desc = 選擇 DSMaster 的顯示語言
settings-language-system = 使用系統語言

enum-theme-dark = 深色
enum-theme-light = 淺色
enum-theme-system = 依系統設定

enum-appear-auto-white = 自動（白色）
enum-appear-auto-black = 自動（黑色）
enum-appear-ds-white = DS 白色
enum-appear-ds-black = DS 黑色
enum-appear-edge-white = Edge 白色
enum-appear-edge-black = Edge 黑色

settings-appearance-title = 外觀
settings-appearance-subtitle = 調整配色方案、強調色、系統主題跟隨和通知中的控制器圖片
settings-appearance-mode = 外觀模式
settings-appearance-mode-desc = 切換深色、淺色或跟隨系統
settings-palette-title = 調色盤
settings-palette-desc = 每張卡片都展示了 DSMaster 應用該配色後的效果。
settings-accent-title = 輔色
settings-accent-default-tip = 使用 { $palette } 的預設強調色（{ $accent }）
settings-accent-lightbar = 光條
settings-accent-lightbar-tip = 取用當前設定檔的光條顏色，並調整對比度
settings-accent-desc-lightbar-active = 與當前設定檔的光條顏色一致，已調整對比度
settings-accent-desc-lightbar-fallback = 當前使用配色方案的預設值。請在「燈光」中開啟靜態或隨輸入變化的光條顏色。
settings-accent-desc-default = 使用當前配色方案的預設強調色
settings-accent-desc-custom = 應用於開關、滑桿、活動索引標籤和焦點外框
settings-popup-art-title = 通知中的控制器圖片
settings-popup-art-desc = 自動辨識 DualSense 或 Edge。可以選擇白色、黑色或手動指定型號。
settings-reduce-motion-title = 減少動態效果
settings-reduce-motion-desc = 關閉控件滑動、卡片依次出現和細微過渡等介面動畫

settings-startup-title = 啟動與系統匣
settings-no-tray-title = 未檢測到系統匣
settings-no-tray-body = 關閉視窗時將結束 DSMaster。
settings-work-bg-title = 在背景執行
settings-work-bg-desc = 關閉視窗後繼續在系統匣中運行
settings-start-min-title = 啟動時最小化
settings-start-min-desc = 啟動時在背景執行於系統匣
settings-sep-batt-title = 獨立電量圖示
settings-hide-to-tray = 隱藏至系統匣

settings-drivers-recheck = 重新檢查
settings-drivers-finishing = 正在完成…
settings-drivers-refreshing = 正在刷新 { $name } 的狀態…
settings-drivers-installing-title = { $os ->
    [windows] 正在安裝驅動程式
   *[linux] 正在設定權限
}
settings-drivers-action-rec = 建議採取操作
settings-drivers-not-supported = 不支持
settings-active-hw-title = 已連線的硬體
settings-active-hw-desc = 當前透過 USB 或藍牙檢測到的控制器
settings-active-hw-none = 未檢測到控制器
settings-active-hw-multi = 已連線 { $count } 個控制器 · { $model }（{ $transport }）

settings-notif-title = 通知
settings-notif-test = 測試通知
settings-notif-desktop-title = 桌面通知
settings-notif-desktop-desc = 在控制器連接、中斷連線或電量不足時顯示通知
settings-notif-custom-title = 自訂懸浮通知
settings-notif-sound-title = 自訂通知音效
settings-notif-sound-desc = 顯示控制器通知時播放自訂提示音
settings-notif-vol-label = 提示音音量
settings-notif-size-title = 自訂通知大小
settings-notif-size-desc = 當前縮放比例：{ $scale }%
settings-notif-conn-title = 連線與中斷連線通知
settings-notif-conn-desc = 在 DualSense 連接或中斷連線時通知
settings-notif-low-title = 低電量提醒
settings-notif-low-desc = 當電量降到低電量臨界值時發出警告

settings-integrations-title = 集成（CemuHook 和 DSX 模組）
settings-dsu-title = CemuHook / DSU 伺服器
settings-dsu-desc = 向模擬器（Cemu、Dolphin、Ryujinx、RPCS3）傳輸經過校準的陀螺儀和加速度計資料以及觸碰板資料
settings-dsu-listening = { $clients ->
    [one] 正在監聽 127.0.0.1:{ $port } · 1 個使用者端
   *[other] 正在監聽 127.0.0.1:{ $port } · { $clients } 個使用者端
}
settings-starting-on-port = 正在連接埠 { $port } 上啟動
settings-dsx-title = DSX UDP 模組伺服器
settings-dsx-desc = 監聽 DSX 的 UDP 連接埠（6969），讓遊戲模組控制自適應扳機和指示燈
settings-dsx-state-active = 模組控制已啟用
settings-dsx-state-waiting = 正在等待模組
settings-dsx-listening = 正在監聽 127.0.0.1:{ $port } · { $state }（{ $packets } 個封包）
settings-dsx-reset-btn = 取消模組控制
settings-dsx-reset-notice = 已取消 DSX 模組控制

settings-updates-title = 更新
settings-updates-checking = 正在檢查…
settings-updates-updating = 正在更新…
settings-updates-check-now = 立即檢查
settings-updates-ready = DSMaster v{ $version } 已準備就緒
settings-updates-verified = 已透過 GitHub Releases 發佈的 SHA-256 總和檢查碼驗證。
settings-updates-auto-title = 啟動時檢查更新
settings-updates-auto-desc = 在後台檢查 GitHub Releases 是否有新版 DSMaster
settings-updates-installed-title = 已安裝版本
settings-updates-installed-desc = 來源：GitHub Releases（tassak-dozu/DSMaster）

settings-config-title = 組態與資料
settings-config-subtitle = 設定檔和應用程式偏好以 TOML 格式儲存在本地
settings-config-open-folder = 開啟組態資料夾
settings-config-open-failed = 無法打開資料夾：{ $err }
settings-config-reload = 從磁碟重新載入
settings-config-reloaded = 已重新載入組態
settings-config-reset = 重設所有設定
settings-config-reset-done = 已恢復預設設定

updater-available-notice = 有可用更新：v{ $version }
updater-up-to-date = 已是最新版本
updater-up-to-date-notice = DSMaster v{ $version } 已是最新版本
updater-downloading = 正在下載 DSMaster v{ $version }…
updater-verifying = 正在驗證 v{ $version } 的 SHA-256 總和檢查碼…
updater-extracting = 正在解壓縮 DSMaster v{ $version }…
updater-failed = 更新失敗：{ $err }
updater-phase-downloading = 正在下載…
updater-phase-verifying = 正在驗證…
updater-phase-extracting = 正在解壓縮…
updater-phase-restarting = 正在重新啟動…
updater-phase-failed = 失敗

updater-checking-releases = 正在檢查 GitHub Releases…
