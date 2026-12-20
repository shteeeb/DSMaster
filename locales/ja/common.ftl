app-name = DSMaster

action-cancel = キャンセル
action-save = 保存
action-close = 閉じる
action-apply = 適用
action-reset = リセット
action-delete = 削除
action-remove = 取り除く
action-add = 追加
action-browse = 参照
action-open = 開く
action-copy = コピー
action-copied = コピーしました
action-done = 完了
action-confirm = 確定
action-enable = 有効にする
action-disable = 無効にする
action-refresh = 更新
action-retry = 再試行
action-dismiss = 閉じる
action-dismiss-esc = 閉じる（Esc）
action-disconnect = 接続を解除
action-later = 後で
action-not-now = 今はしない
action-import = インポート

state-on = オン
state-off = オフ
state-enabled = 有効
state-disabled = 無効
state-auto = 自動
state-none = なし
state-default = 既定
state-active = 有効
state-ready = 準備完了
state-idle = 待機中
state-connected = 接続済み
state-disconnected = 未接続
state-unknown = 不明
state-charging = 充電中

emu-passthrough = パススルー
emu-off = オフ
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Bluetooth オーディオ
audio-route-bt-haptics = Bluetooth ハプティクス
audio-route-headset = ヘッドセット
audio-route-usb = USB オーディオ
audio-route-idle = 待機中

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 が見つかりません。仮想 DualSense を使うには vadimgrn/usbip-win2 をインストールしてください。
    [macos] macOS では仮想 DualSense を利用できません。パススルーモードを使用してください。
   *[linux] DualShock 4 や DualSense をエミュレートするには、設定 → システム権限で仮想 DualSense を設定してください。
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus が見つかりません。Nefarius ViGEmBus をインストールしてください。
    [macos] macOS では仮想コントローラーを利用できません。パススルーモードを使用してください。
   *[linux] Xbox 360 コントローラーをエミュレートするには、設定 → システム権限で仮想コントローラーを設定してください。
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 で仮想 USB DualSense をエミュレートします
   *[linux] 仮想 DualSense をエミュレートします
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 ドライバー（vadimgrn/usbip-win2）を手動でインストールする必要があります
    [macos] macOS では利用できません。パススルーモードを使用してください。
   *[linux] 権限が必要です。設定 → システム権限を開いてください。
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide ドライバーがインストールされていません
    [macos] macOS では物理コントローラーを隠せません
   *[linux] コントローラーを隠すには、設定 → システム権限で権限を設定してください。
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide エラー
   *[linux] コントローラーを隠せませんでした
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide で物理 DualSense を隠しています。クリックすると再表示します。
   *[linux] ゲームやアプリから物理 DualSense を隠しています。クリックすると再表示します。
}

platform-cloak-tooltip-off = { $os ->
    [windows] 二重入力を防ぐため、HidHide で物理 DualSense を隠す
    [macos] macOS では物理 DualSense を隠せません
   *[linux] 二重入力を防ぐため、ゲームから物理 DualSense を隠す
}

platform-audio-device-card-title = { $os ->
    [windows] Windows オーディオデバイス（スピーカーとマイク）
    [macos] システムオーディオデバイス（CoreAudio）
   *[linux] システムオーディオデバイス（PipeWire または PulseAudio）
}

platform-audio-device-requirement = { $os ->
    [windows] Windows の仮想オーディオエンドポイントを登録するには、usbip-win2 ドライバーが必要です。
    [macos] macOS で仮想オーディオエンドポイントを作成するには、CoreAudio HAL プラグインが必要です。
   *[linux] DualSense のオーディオデバイスを作成するにはデバイス権限が必要です。
}

platform-usb-mic-note = { $os ->
    [windows] USB 接続中は、コントローラーのマイクを通常の USB マイクとして使えます。Windows のサウンド設定かアプリで「DualSense Wireless Controller」を入力に選択してください。上のメーターは Bluetooth マイクのレベルを示します。
    [macos] USB でコントローラーのマイクを使うには、システム設定 → サウンド、またはアプリで「DualSense Wireless Controller」を入力に選択してください。
   *[linux] USB でコントローラーのマイクを使うには、サウンド設定かアプリで「DualSense Wireless Controller」を入力に選択してください。
}

platform-open-driver-settings = { $os ->
    [windows] ドライバー設定を開く
   *[linux] 権限設定を開く
}

platform-audio-cloak-warning = { $os ->
    [windows] 仮想コントローラーを使い、HidHide で物理コントローラーを隠すと、Bluetooth マイクによる Steam の誤入力を防げます。
    [macos] USB で接続すると、macOS のサウンド設定で DualSense のマイクを直接選択できます。
   *[linux] 仮想コントローラーを使い、物理コントローラーを隠すと、Bluetooth マイク使用時のゲームの二重入力を防げます。Steam Input には物理コントローラーが表示される場合があります。
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows のサウンド設定にスピーカーを登録します
    [macos] 仮想スピーカー出力です。macOS では CoreAudio HAL プラグインが必要です。
   *[linux] PipeWire または PulseAudio に DualSense のスピーカー出力を作成します
}

platform-audio-mic-desc = { $os ->
    [windows] Windows のサウンド設定にマイクを登録します
    [macos] 仮想マイク入力です。macOS では CoreAudio HAL プラグインが必要です。
   *[linux] PipeWire または PulseAudio に DualSense のマイク入力を作成します
}

platform-sys-mic-badge = { $os ->
    [windows] Windows マイク
    [macos] Mac マイク
   *[linux] システムマイク
}

platform-sys-mic-toggle-title = { $os ->
    [windows] マイクボタンで Windows のマイクを操作
   *[linux] マイクボタンでシステムマイクを操作
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows の既定のマイクのミュートを切り替え、オレンジ色の LED を同期します。ミュートボタンの個別割り当ては無効になります。
    [macos] macOS の既定の CoreAudio マイクのミュートを切り替え、オレンジ色の LED を同期します。ミュートボタンの個別割り当ては無効になります。
   *[linux] PipeWire または PulseAudio の既定のマイクのミュートを切り替え、オレンジ色の LED を同期します。ミュートボタンの個別割り当ては無効になります。
}

platform-sys-mic-locked-info = { $os ->
    [windows] ミュートボタンは Windows のマイクを操作しています。割り当てやショートカットを変更するには、上の「マイクボタンで Windows のマイクを操作」をオフにしてください。
   *[linux] ミュートボタンはシステムマイクを操作しています。割り当てやショートカットを変更するには、上の「マイクボタンでシステムマイクを操作」をオフにしてください。
}

platform-hotkey-record-prompt = { $os ->
    [windows] いずれかのキーを押してください…（Esc でキャンセル）
   *[linux] このウィンドウでいずれかのキーを押してください…（Esc でキャンセル）
}

platform-macro-step-record-prompt = { $os ->
    [windows] このステップのキーを押してください…（Esc でキャンセル）
   *[linux] このウィンドウで、このステップのキーを押してください…（Esc でキャンセル）
}

platform-separate-battery-tray-desc = { $os ->
    [windows] コントローラーの接続中に限り、バッテリー残量を別のトレイアイコンに表示します。一度ピン留めすると、切断時に自動で非表示になります。
    [macos] コントローラーの接続中に限り、バッテリー残量をメニューバーの別のアイコンに表示します。
   *[linux] コントローラーの接続中に限り、バッテリー残量を別のトレイアイコンに表示します。
}

platform-run-at-startup-title = { $os ->
    [windows] Windows の起動時に実行
   *[linux] ログイン時に起動
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows へのサインイン時に DSMaster を自動起動します
    [macos] macOS へのログイン時に DSMaster を自動起動します
   *[linux] ログイン時に DSMaster を自動起動します
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] スタートアップのレジストリエラー
    [macos] ログイン項目エラー
   *[linux] 自動起動エラー
}

platform-drivers-card-title = { $os ->
    [windows] システムドライバー
   *[linux] システム権限
}

platform-settings-subtitle = { $os ->
    [windows] アプリの起動、通知、連携機能、システムドライバー、ローカル設定
   *[linux] アプリの起動、通知、連携機能、システム権限、ローカル設定
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] アクセシビリティ
   *[linux] 仮想コントローラー
}

platform-vigem-row-desc = { $os ->
    [windows] 仮想の Xbox 360 と DualShock 4 コントローラーをエミュレートします
    [macos] コントローラーの割り当てからマウス、キーボード、メディアキーの入力を送るのに必要です
   *[linux] Xbox 360 コントローラー、マウス、キーボードをエミュレートできます
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] 入力監視
   *[linux] コントローラーへのアクセス
}

platform-hidhide-row-desc = { $os ->
    [windows] 物理 DualSense を隠して二重入力を防ぎます
    [macos] USB や Bluetooth 経由で DualSense の入力を読み取るのに必要です
   *[linux] DSMaster が DualSense の入力を読み取り、ゲームから隠して二重入力を防げるようにします
}

platform-hidhide-row-desc-arm64 = 二重入力を防ぐため物理 DualSense を隠します · ARM64 では手動でインストールします（ガイドを開きます）

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] 仮想コントローラーと非表示機能
   *[linux] 仮想 DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense エミュレーション用の仮想 USB ホストです。厳格なアンチチートを使うゲームではパススルーを選んでください。
    [macos] macOS では Xbox 360、DS4、DualSense のエミュレーションや非表示機能を利用できません。パススルーを使用してください。
   *[linux] DualShock 4 または DualSense をエミュレートできます。厳格なアンチチートを使うゲームではパススルーを選んでください。
}

platform-driver-install-button = { $os ->
    [windows] インストール
    [macos] システム設定を開く
   *[linux] 権限を設定
}

platform-driver-status-ok = { $os ->
    [windows] インストール済み
    [macos] 許可済み
   *[linux] 準備完了
}

platform-driver-status-missing = { $os ->
    [windows] 未インストール
    [macos] 未許可
   *[linux] アクセス権なし
}

platform-driver-phase-downloading = { $os ->
    [windows] ダウンロード中…
    [macos] 開いています…
   *[linux] 準備中…
}

platform-driver-phase-running = { $os ->
    [windows] インストール中…
    [macos] 開いています…
   *[linux] 認証中…
}

platform-drivers-missing-hint = { $os ->
    [windows] 未インストールのドライバーの「インストール」をクリックすると、公式インストーラーが起動します
    [macos] システム設定を開き、DSMaster に「入力監視」と「アクセシビリティ」を許可してください
   *[linux] DSMaster がコントローラーにアクセスできるように権限を設定します。パスワードは一度だけ求められます。
}

platform-drivers-refreshed-notice = { $os ->
    [windows] ドライバーの状態を更新しました
   *[linux] 権限の状態を更新しました
}

platform-custom-popup-desc = { $os ->
    [windows] Windows の既定の通知の代わりに DSMaster のオーバーレイを表示します
    [macos] コントローラーの状態を通知します。通知音は切り替えられます。
   *[linux] 標準のデスクトップ通知の代わりに DSMaster のオーバーレイを表示します
}

platform-driver-install-started = { $os ->
    [windows] { $name } のインストーラーをダウンロード中…
    [macos] システム設定を開いています…
   *[linux] デバイス権限を設定する準備中…
}

platform-driver-install-running = { $os ->
    [windows] { $name } のインストーラーを実行中…
    [macos] システム設定の「プライバシーとセキュリティ」を開いています…
   *[linux] パスワードの入力を待っています…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } をインストールしました。Xbox 360 や DS4 を有効にするには DSMaster を再起動してください。
    [macos] システム設定を開きました。権限を許可し、指示があれば DSMaster を再起動してください。
   *[linux] 権限を設定しました。適用するにはコントローラーを接続し直してください。
}

platform-driver-installed = { $os ->
    [windows] { $name } をインストールしました
    [macos] システム設定を開きました。権限を許可し、指示があれば DSMaster を再起動してください。
   *[linux] 権限を設定しました。適用するにはコントローラーを接続し直してください。
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } のインストーラーが終了しました。再確認するか、求められた場合は再起動してください。
    [macos] システム設定を開きました。DSMaster に入力監視とアクセシビリティの権限を許可してください。
   *[linux] 設定は完了しましたが、アクセス権はまだ有効になっていません。コントローラーを接続し直すかログインし直してから、「再確認」をクリックしてください。
}

platform-driver-install-failed = { $os ->
    [windows] { $name } のインストールに失敗しました：{ $err }
   *[linux] 権限を設定できませんでした：{ $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name } の公式インストーラーをダウンロード中…
    [macos] システム設定を開いています…
   *[linux] 権限を設定する準備中…
}

platform-driver-footer-running = { $os ->
    [windows] 続けるには { $name } のインストーラーで操作を完了してください
    [macos] システム設定 → プライバシーとセキュリティで DSMaster を許可してください
   *[linux] 設定を完了するには、画面の指示に従ってパスワードを入力してください
}

action-select = 選択…
notice-tray-unavailable-minimized = システムトレイが見つからないため、ウィンドウを最小化しました。
notice-reset-to-default = 既定値に戻しました
