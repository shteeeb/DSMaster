profiles-title = プロファイル
profiles-subtitle = ゲームのウィンドウを選択すると、そのゲームの設定を自動で適用します
profiles-auto-switch = 自動切り替え
profiles-import-dsx = DSX からインポート
profiles-new = 新規プロファイル

profiles-moved-game = { $exe } を「{ $from }」から移動しました
profiles-link-game-prompt = ゲームを関連付ける
profiles-clipboard-empty = クリップボードにインポートできるテキストがありません
profiles-clipboard-invalid = クリップボードの内容は有効な DSMaster のプロファイル TOML ではありません
profiles-imported-default-name = インポート済み
profiles-imported-notice = プロファイル「{ $name }」をインポートしました
profiles-dsx-not-installed = DSX が Steam ライブラリに見つかりません
profiles-dsx-none-found = DSX のプロファイルが見つかりません
profiles-dsx-imported = { $count ->
    [one] DSX プロファイルを 1 件インポートしました
   *[other] DSX プロファイルを { $count } 件インポートしました
}
profiles-copied-toml = 「{ $name }」をクリップボードにコピーしました
profiles-export-failed = エクスポートに失敗しました：{ $err }

profiles-no-games = ゲームなし
profiles-games-count = ゲーム { $count } 件
profiles-default-buttons = 既定のボタン配置
profiles-remapped-buttons = { $count ->
    [one] 1 個のボタンを再割り当て
   *[other] { $count } 個のボタンを再割り当て
}
profiles-summary = { $emu } · カーブ：{ $curve } · { $remapped }
profiles-active-badge = 使用中のプロファイル
profiles-activate = 有効にする

profiles-controllers-title = コントローラー
profiles-controllers-desc = 固定したコントローラーは、ゲームが他のコントローラーのプロファイルを切り替えても、このプロファイルを使い続けます。
profiles-unpin-tip = 固定を解除して使用中のプロファイルに従う
profiles-following-active = 使用中のプロファイルに従う
profiles-use-here = このコントローラーで使う

profiles-games-title = ゲーム
profiles-add-game = ゲームを追加
profiles-games-desc-on = 登録したゲームのウィンドウを選択すると、このプロファイルが有効になります。
profiles-games-desc-off = 自動切り替えがオフのため、登録したゲームを起動してもプロファイルは切り替わりません。
profiles-games-empty = ゲームが登録されていません。
profiles-picker-running = 実行中
profiles-picker-recent = 最近使ったゲーム
profiles-picker-empty = ゲームを一度起動すると、ここに表示されます。
profiles-browse-exe = ゲームの .exe を探す…

profiles-duplicate = 複製
profiles-copy-toml = TOML としてコピー
profiles-reset-settings = 設定をリセット
profiles-delete-confirm-msg = 「{ $name }」を削除しますか？この操作は元に戻せません。
profiles-delete-confirm-btn = 削除を確定

profiles-numbered-name = プロファイル { $number }
