settings-title = 設定

settings-tab-general = 一般
settings-tab-drivers = { $os ->
    [windows] ドライバー
   *[linux] 権限
}
settings-tab-integrations = 連携機能
settings-tab-updates = 更新とデータ

settings-language-title = 言語
settings-language-desc = DSMaster の表示言語を選択します
settings-language-system = システムの言語

enum-theme-dark = ダーク
enum-theme-light = ライト
enum-theme-system = システムに従う

enum-appear-auto-white = 自動（白）
enum-appear-auto-black = 自動（黒）
enum-appear-ds-white = DS 白
enum-appear-ds-black = DS 黒
enum-appear-edge-white = Edge 白
enum-appear-edge-black = Edge 黒

settings-appearance-title = 外観
settings-appearance-subtitle = 配色、アクセント、OS のテーマとの連動、通知に表示するコントローラー画像を設定します
settings-appearance-mode = 表示モード
settings-appearance-mode-desc = ダーク、ライト、システムに従う、から選べます
settings-palette-title = カラーパレット
settings-palette-desc = 各カードで、そのパレットを選んだときの DSMaster を確認できます。
settings-accent-title = アクセントカラー
settings-accent-default-tip = { $palette } の標準アクセントカラー（{ $accent }）を使用
settings-accent-lightbar = ライトバー
settings-accent-lightbar-tip = 使用中のプロファイルのライトバーの色を、コントラストを調整して使います
settings-accent-desc-lightbar-active = 使用中のプロファイルのライトバーの色を使用（コントラスト調整済み）
settings-accent-desc-lightbar-fallback = パレットの既定色を使用中です。ライト設定で固定色か反応する色を有効にしてください。
settings-accent-desc-default = 使用中のパレットの標準アクセントカラーを使用中です
settings-accent-desc-custom = スイッチ、スライダー、使用中のタブ、フォーカス枠に適用されます
settings-popup-art-title = 通知に表示するコントローラー画像
settings-popup-art-desc = DualSense と Edge を自動検出します。白か黒のほか、機種も選べます。
settings-reduce-motion-title = アニメーションを減らす
settings-reduce-motion-desc = 操作部品のスライド、カードが順番に表示される演出、画面の細かな遷移を無効にします

settings-startup-title = 起動とシステムトレイ
settings-no-tray-title = システムトレイが見つかりません
settings-no-tray-body = ウィンドウを閉じると DSMaster が終了します。
settings-work-bg-title = バックグラウンドで実行
settings-work-bg-desc = ウィンドウを閉じてもシステムトレイで動作を続けます
settings-start-min-title = 最小化して起動
settings-start-min-desc = 起動時にウィンドウを表示せず、システムトレイに格納します
settings-sep-batt-title = バッテリーを別のアイコンで表示
settings-hide-to-tray = システムトレイに隠す

settings-drivers-recheck = 再確認
settings-drivers-finishing = 完了処理中…
settings-drivers-refreshing = { $name } の状態を更新中…
settings-drivers-installing-title = { $os ->
    [windows] ドライバーをインストール中
   *[linux] 権限を設定中
}
settings-drivers-action-rec = 操作をおすすめします
settings-drivers-not-supported = 非対応
settings-active-hw-title = 接続中の機器
settings-active-hw-desc = USB または Bluetooth で検出されたコントローラー
settings-active-hw-none = コントローラーが見つかりません
settings-active-hw-multi = { $count } 台接続中 · { $model }（{ $transport }）

settings-notif-title = 通知
settings-notif-test = 通知をテスト
settings-notif-desktop-title = デスクトップ通知
settings-notif-desktop-desc = コントローラーの接続、切断、バッテリー残量低下を通知します
settings-notif-custom-title = 独自のポップアップ通知
settings-notif-sound-title = 独自のポップアップ通知音
settings-notif-sound-desc = コントローラーのポップアップが表示されたときに通知音を再生します
settings-notif-vol-label = 通知音の音量
settings-notif-size-title = 独自のポップアップの大きさ
settings-notif-size-desc = 現在の倍率：{ $scale }%
settings-notif-conn-title = 接続と切断の通知
settings-notif-conn-desc = DualSense の接続や切断を通知します
settings-notif-low-title = バッテリー残量低下の通知
settings-notif-low-desc = バッテリー残量が設定した残量以下になったときに通知します

settings-integrations-title = 連携機能（CemuHook と DSX Mod）
settings-dsu-title = CemuHook / DSU サーバー
settings-dsu-desc = 補正済みのジャイロと加速度計のデータ、およびタッチパッドのデータをエミュレーター（Cemu、Dolphin、Ryujinx、RPCS3）に送信します
settings-dsu-listening = { $clients ->
    [one] 127.0.0.1:{ $port } で待機中 · クライアント 1 件
   *[other] 127.0.0.1:{ $port } で待機中 · クライアント { $clients } 件
}
settings-starting-on-port = ポート { $port } で起動中
settings-dsx-title = DSX UDP Mod サーバー
settings-dsx-desc = DSX の UDP ポート（6969）を開き、ゲームの Mod からアダプティブトリガーや LED を操作できるようにします
settings-dsx-state-active = Mod が制御中
settings-dsx-state-waiting = Mod の接続待ち
settings-dsx-listening = 127.0.0.1:{ $port } で待機中 · { $state }（{ $packets } パケット）
settings-dsx-reset-btn = Mod による制御を解除
settings-dsx-reset-notice = DSX Mod による制御を解除しました

settings-updates-title = 更新
settings-updates-checking = 確認中…
settings-updates-updating = 更新中…
settings-updates-check-now = 今すぐ確認
settings-updates-ready = DSMaster v{ $version } の準備ができました
settings-updates-verified = GitHub Releases の SHA-256 チェックサムで確認済みです。
settings-updates-auto-title = 起動時に更新を確認する
settings-updates-auto-desc = バックグラウンドで GitHub Releases を確認し、新しい DSMaster があるか調べます
settings-updates-installed-title = インストール済みのバージョン
settings-updates-installed-desc = 配布元：GitHub Releases（tassak-dozu/DSMaster）

settings-config-title = 構成とデータ
settings-config-subtitle = プロファイルとアプリ設定はローカルに TOML 形式で保存されます
settings-config-open-folder = 設定フォルダーを開く
settings-config-open-failed = フォルダーを開けませんでした：{ $err }
settings-config-reload = ディスクから再読み込み
settings-config-reloaded = 設定を再読み込みしました
settings-config-reset = すべての設定をリセット
settings-config-reset-done = 既定の設定に戻しました

updater-available-notice = 更新を利用できます：v{ $version }
updater-up-to-date = 最新
updater-up-to-date-notice = DSMaster v{ $version } は最新です
updater-downloading = DSMaster v{ $version } をダウンロード中…
updater-verifying = v{ $version } の SHA-256 チェックサムを確認中…
updater-extracting = DSMaster v{ $version } を展開中…
updater-failed = 更新に失敗しました：{ $err }
updater-phase-downloading = ダウンロード中…
updater-phase-verifying = 検証中…
updater-phase-extracting = 展開中…
updater-phase-restarting = 再起動中…
updater-phase-failed = 失敗

updater-checking-releases = GitHub Releases を確認中…
