profiles-title = 設定檔
profiles-subtitle = 切換到遊戲視窗時，自動套用該遊戲的設定
profiles-auto-switch = 自動切換
profiles-import-dsx = 從 DSX 匯入
profiles-new = 新增設定檔

profiles-moved-game = 已將 { $exe } 從「{ $from }」移出
profiles-link-game-prompt = 關聯遊戲
profiles-clipboard-empty = 剪貼簿中沒有可匯入的文本
profiles-clipboard-invalid = 剪貼簿中的文本不是有效的 DSMaster 設定檔 TOML
profiles-imported-default-name = 已匯入
profiles-imported-notice = 已匯入設定檔「{ $name }」
profiles-dsx-not-installed = 所有 Steam 庫中均未安裝 DSX
profiles-dsx-none-found = 未找到 DSX 設定檔
profiles-dsx-imported = { $count ->
    [one] 已匯入 1 個 DSX 設定檔
   *[other] 已匯入 { $count } 個 DSX 設定檔
}
profiles-copied-toml = 已將「{ $name }」複製到剪貼簿
profiles-export-failed = 匯出失敗：{ $err }

profiles-no-games = 無遊戲
profiles-games-count = { $count } 個遊戲
profiles-default-buttons = 預設按鍵
profiles-remapped-buttons = { $count ->
    [one] 已重新組態 1 個按鍵
   *[other] 已重新組態 { $count } 個按鍵
}
profiles-summary = { $emu } · { $curve }曲線 · { $remapped }
profiles-active-badge = 使用中的設定檔
profiles-activate = 啟用

profiles-controllers-title = 控制器
profiles-controllers-desc = 已固定的控制器會保留此設定檔，其他控制器仍會隨遊戲切換。
profiles-unpin-tip = 取消固定以使用當前設定檔
profiles-following-active = 使用當前設定檔
profiles-use-here = 用於此控制器

profiles-games-title = 遊戲
profiles-add-game = 新增遊戲
profiles-games-desc-on = 切換到其中一個遊戲的視窗時，將啟用此設定檔。
profiles-games-desc-off = 自動切換已關閉。切換到這些遊戲時會繼續使用原設定檔。
profiles-games-empty = 尚未連結任何遊戲。
profiles-picker-running = 正在運行
profiles-picker-recent = 最近使用
profiles-picker-empty = 啟動一次遊戲後，遊戲就會顯示在這裡。
profiles-browse-exe = 瀏覽並選擇遊戲的 .exe 檔案…

profiles-duplicate = 製作副本
profiles-copy-toml = 複製為 TOML
profiles-reset-settings = 重設設定
profiles-delete-confirm-msg = 要刪除「{ $name }」嗎？此動作無法復原。
profiles-delete-confirm-btn = 確認刪除

profiles-numbered-name = 設定檔 { $number }
