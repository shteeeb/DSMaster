app-name = DSMaster

action-cancel = Batal
action-save = Simpan
action-close = Tutup
action-apply = Guna
action-reset = Tetapkan semula
action-delete = Padam
action-remove = Alih keluar
action-add = Tambah
action-browse = Semak imbas
action-open = Buka
action-copy = Salin
action-copied = Disalin
action-done = Selesai
action-confirm = Sahkan
action-enable = Dayakan
action-disable = Nyahdayakan
action-refresh = Muat semula
action-retry = Cuba lagi
action-dismiss = Tutup pemberitahuan
action-dismiss-esc = Tutup pemberitahuan (Esc)
action-disconnect = Putuskan sambungan
action-later = Kemudian
action-not-now = Bukan sekarang
action-import = Import

state-on = Hidup
state-off = Mati
state-enabled = Didayakan
state-disabled = Dinyahdayakan
state-auto = Auto
state-none = Tiada
state-default = Lalai
state-active = Aktif
state-ready = Sedia
state-idle = Melahu
state-connected = Disambungkan
state-disconnected = Terputus
state-unknown = Tidak diketahui
state-charging = Sedang dicas

emu-passthrough = Sambungan terus
emu-off = Mati
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Audio Bluetooth
audio-route-bt-haptics = Haptik Bluetooth
audio-route-headset = Set kepala
audio-route-usb = Audio USB
audio-route-idle = Melahu

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 tidak dikesan. Pasang vadimgrn/usbip-win2 untuk menggunakan DualSense maya.
    [macos] Emulasi DualSense tidak tersedia pada macOS. Guna sambungan terus.
   *[linux] Untuk meniru DualShock 4 atau DualSense, sediakan DualSense maya dalam Tetapan → Kebenaran sistem.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus tidak dikesan. Pasang Nefarius ViGEmBus.
    [macos] Emulasi alat kawalan tidak tersedia pada macOS. Guna sambungan terus.
   *[linux] Untuk meniru alat kawalan Xbox 360, sediakan Alat kawalan maya dalam Tetapan → Kebenaran sistem.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Emulasi DualSense USB maya melalui usbip-win2
   *[linux] Emulasi DualSense maya
}

platform-vds-tooltip-missing = { $os ->
    [windows] Memerlukan pemacu usbip-win2 (vadimgrn/usbip-win2) yang dipasang secara manual
    [macos] Tidak tersedia pada macOS. Guna sambungan terus.
   *[linux] Sediakan kebenaran dalam Tetapan → Kebenaran sistem.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Pemacu HidHide belum dipasang
    [macos] Alat kawalan fizikal tidak boleh disembunyikan pada macOS
   *[linux] Sediakan kebenaran untuk menyembunyikan alat kawalan dalam Tetapan → Kebenaran sistem.
}

platform-cloak-error-prefix = { $os ->
    [windows] Ralat HidHide
   *[linux] Alat kawalan tidak dapat disembunyikan
}

platform-cloak-tooltip-on = { $os ->
    [windows] DualSense fizikal disembunyikan melalui HidHide. Klik untuk memaparkannya semula.
   *[linux] DualSense fizikal disembunyikan daripada permainan dan aplikasi. Klik untuk memaparkannya semula.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Sembunyikan DualSense fizikal melalui HidHide untuk mengelakkan input berganda
    [macos] DualSense fizikal tidak boleh disembunyikan pada macOS
   *[linux] Sembunyikan DualSense fizikal daripada permainan untuk mengelakkan input berganda
}

platform-audio-device-card-title = { $os ->
    [windows] Peranti audio Windows (pembesar suara dan mikrofon)
    [macos] Peranti audio sistem (CoreAudio)
   *[linux] Peranti audio sistem (PipeWire atau PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Pemacu usbip-win2 diperlukan untuk mendaftarkan peranti audio maya dalam Windows.
    [macos] Pemalam CoreAudio HAL diperlukan untuk membuat peranti audio sistem maya pada macOS.
   *[linux] Kebenaran peranti diperlukan untuk membuat peranti audio DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] Apabila disambungkan melalui USB, mikrofon alat kawalan berfungsi seperti mikrofon USB biasa. Pilih «DualSense Wireless Controller» sebagai input dalam tetapan bunyi Windows atau aplikasi anda. Meter di atas menunjukkan mikrofon Bluetooth.
    [macos] Untuk menggunakan mikrofon alat kawalan melalui USB, pilih «DualSense Wireless Controller» sebagai input dalam Tetapan Sistem → Bunyi atau dalam aplikasi anda.
   *[linux] Untuk menggunakan mikrofon alat kawalan melalui USB, pilih «DualSense Wireless Controller» sebagai input dalam tetapan bunyi atau aplikasi anda.
}

platform-open-driver-settings = { $os ->
    [windows] Buka tetapan pemacu
   *[linux] Buka tetapan kebenaran
}

platform-audio-cloak-warning = { $os ->
    [windows] Sembunyikan alat kawalan fizikal dengan HidHide dan gunakan alat kawalan maya untuk mengelakkan input tidak diingini dalam Steam ketika menggunakan mikrofon Bluetooth.
    [macos] Sambungkan DualSense melalui USB untuk menggunakan mikrofonnya terus dalam tetapan Bunyi macOS.
   *[linux] Sembunyikan alat kawalan fizikal dan guna alat kawalan maya supaya mikrofon Bluetooth tidak menyebabkan input berganda. Steam Input mungkin masih mengesan alat kawalan.
}

platform-audio-speaker-desc = { $os ->
    [windows] Mendaftarkan output pembesar suara dalam tetapan Bunyi Windows
    [macos] Output pembesar suara maya. Memerlukan pemalam CoreAudio HAL pada macOS.
   *[linux] Membuat output pembesar suara DualSense dalam PipeWire atau PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Mendaftarkan input mikrofon dalam tetapan Bunyi Windows
    [macos] Input mikrofon maya. Memerlukan pemalam CoreAudio HAL pada macOS.
   *[linux] Membuat input mikrofon DualSense dalam PipeWire atau PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Mikrofon Windows
    [macos] Mikrofon Mac
   *[linux] Mikrofon sistem
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Butang mikrofon mengawal mikrofon Windows
   *[linux] Butang mikrofon mengawal mikrofon sistem
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Membisukan atau menghidupkan semula mikrofon lalai Windows dan menyegerakkan LED jingga. Pemetaan semula butang bisu dinyahdayakan.
    [macos] Membisukan atau menghidupkan semula mikrofon lalai CoreAudio dan menyegerakkan LED jingga. Pemetaan semula butang bisu dinyahdayakan.
   *[linux] Membisukan atau menghidupkan semula mikrofon lalai PipeWire atau PulseAudio dan menyegerakkan LED jingga. Pemetaan semula butang bisu dinyahdayakan.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Butang bisu mengawal mikrofon Windows. Matikan pilihan di atas untuk menyesuaikan pemetaan atau pintasannya.
   *[linux] Butang bisu mengawal mikrofon sistem. Matikan pilihan di atas untuk menyesuaikan pemetaan atau pintasannya.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Tekan sebarang kekunci… (Esc untuk batal)
   *[linux] Tekan sebarang kekunci dalam tetingkap ini… (Esc untuk batal)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Tekan kekunci langkah ini… (Esc untuk batal)
   *[linux] Tekan kekunci langkah ini dalam tetingkap ini… (Esc untuk batal)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Tunjukkan aras bateri sebagai ikon dulang berasingan semasa alat kawalan disambungkan. Sematkan sekali untuk menyembunyikannya secara automatik apabila sambungan diputuskan.
    [macos] Tunjukkan aras bateri sebagai ikon bar menu berasingan semasa alat kawalan disambungkan.
   *[linux] Tunjukkan aras bateri sebagai ikon dulang berasingan semasa alat kawalan disambungkan.
}

platform-run-at-startup-title = { $os ->
    [windows] Lancarkan semasa Windows dimulakan
   *[linux] Lancarkan semasa log masuk
}

platform-run-at-startup-desc = { $os ->
    [windows] Lancarkan DSMaster secara automatik semasa log masuk ke Windows
    [macos] Lancarkan DSMaster secara automatik semasa log masuk ke macOS
   *[linux] Lancarkan DSMaster secara automatik semasa log masuk
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Ralat pendaftaran permulaan
    [macos] Ralat item log masuk
   *[linux] Ralat permulaan automatik
}

platform-drivers-card-title = { $os ->
    [windows] Pemacu sistem
   *[linux] Kebenaran sistem
}

platform-settings-subtitle = { $os ->
    [windows] Permulaan, pemberitahuan, penyepaduan, pemacu sistem dan konfigurasi setempat
   *[linux] Permulaan, pemberitahuan, penyepaduan, kebenaran sistem dan konfigurasi setempat
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Kebolehcapaian
   *[linux] Alat kawalan maya
}

platform-vigem-row-desc = { $os ->
    [windows] Meniru alat kawalan Xbox 360 dan DualShock 4 maya
    [macos] Diperlukan untuk menghantar input tetikus, papan kekunci dan kekunci media daripada alat kawalan
   *[linux] Membolehkan emulasi alat kawalan Xbox 360, tetikus dan papan kekunci
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Pemantauan Input
   *[linux] Akses alat kawalan
}

platform-hidhide-row-desc = { $os ->
    [windows] Menyembunyikan DualSense fizikal untuk mengelakkan input berganda
    [macos] Diperlukan untuk membaca laporan input DualSense melalui USB dan Bluetooth
   *[linux] Membolehkan DSMaster membaca DualSense dan menyembunyikannya daripada permainan untuk mengelakkan input berganda
}

platform-hidhide-row-desc-arm64 = Menyembunyikan DualSense fizikal untuk mengelakkan input berganda · Pemasangan manual ARM64 (membuka panduan)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Alat kawalan maya dan penyembunyian
   *[linux] DualSense maya
}

platform-vds-row-desc = { $os ->
    [windows] Hos USB maya untuk emulasi DualSense · Guna sambungan terus dengan sistem antitipu yang ketat
    [macos] Emulasi Xbox 360, DS4 dan DualSense serta penyembunyian alat kawalan tidak tersedia pada macOS. Guna sambungan terus.
   *[linux] Membolehkan emulasi DualShock 4 atau DualSense · Guna sambungan terus dengan sistem antitipu yang ketat
}

platform-driver-install-button = { $os ->
    [windows] Pasang
    [macos] Buka Tetapan Sistem
   *[linux] Sediakan kebenaran
}

platform-driver-status-ok = { $os ->
    [windows] Dipasang
    [macos] Diberikan
   *[linux] Sedia
}

platform-driver-status-missing = { $os ->
    [windows] Belum dipasang
    [macos] Tidak diberikan
   *[linux] Tiada akses
}

platform-driver-phase-downloading = { $os ->
    [windows] Memuat turun…
    [macos] Membuka…
   *[linux] Menyediakan…
}

platform-driver-phase-running = { $os ->
    [windows] Memasang…
    [macos] Membuka…
   *[linux] Mengesahkan…
}

platform-drivers-missing-hint = { $os ->
    [windows] Klik Pasang pada pemacu yang tiada untuk menjalankan pemasang rasmi
    [macos] Buka Tetapan Sistem dan berikan kebenaran Pemantauan Input dan Kebolehcapaian kepada DSMaster
   *[linux] Sediakan kebenaran supaya DSMaster boleh mengakses alat kawalan. Kata laluan akan diminta sekali.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Status pemacu dikemas kini
   *[linux] Status kebenaran dikemas kini
}

platform-custom-popup-desc = { $os ->
    [windows] Guna pemberitahuan tindihan DSMaster sebagai ganti pemberitahuan Windows
    [macos] Paparkan pemberitahuan status alat kawalan dengan bunyi pilihan
   *[linux] Guna pemberitahuan tindihan DSMaster sebagai ganti pemberitahuan desktop biasa
}

platform-driver-install-started = { $os ->
    [windows] Memuat turun pemasang { $name }…
    [macos] Membuka Tetapan Sistem…
   *[linux] Menyediakan kebenaran peranti…
}

platform-driver-install-running = { $os ->
    [windows] Menjalankan pemasang { $name }…
    [macos] Membuka Privasi & Keselamatan dalam Tetapan Sistem…
   *[linux] Menunggu kata laluan anda…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } dipasang. Mulakan semula DSMaster untuk mendayakan Xbox 360 dan DS4.
    [macos] Tetapan Sistem dibuka. Berikan kebenaran dan mulakan semula DSMaster jika diminta.
   *[linux] Kebenaran telah disediakan. Sambungkan semula alat kawalan untuk menggunakannya.
}

platform-driver-installed = { $os ->
    [windows] { $name } dipasang
    [macos] Tetapan Sistem dibuka. Berikan kebenaran dan mulakan semula DSMaster jika diminta.
   *[linux] Kebenaran telah disediakan. Sambungkan semula alat kawalan untuk menggunakannya.
}

platform-driver-install-incomplete = { $os ->
    [windows] Pemasang { $name } ditutup. Semak semula atau but semula jika diminta.
    [macos] Tetapan Sistem dibuka. Berikan kebenaran Pemantauan Input dan Kebolehcapaian kepada DSMaster.
   *[linux] Persediaan selesai tetapi akses belum aktif. Sambungkan semula alat kawalan atau log masuk semula, kemudian klik Semak semula.
}

platform-driver-install-failed = { $os ->
    [windows] Pemasangan { $name } gagal: { $err }
   *[linux] Persediaan kebenaran gagal: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Memuat turun pemasang rasmi { $name }…
    [macos] Membuka Tetapan Sistem…
   *[linux] Menyediakan persediaan kebenaran…
}

platform-driver-footer-running = { $os ->
    [windows] Selesaikan pemasangan { $name } untuk meneruskan
    [macos] Dayakan DSMaster dalam Tetapan Sistem → Privasi & Keselamatan
   *[linux] Masukkan kata laluan apabila diminta untuk menyelesaikan persediaan
}

action-select = Pilih…
notice-tray-unavailable-minimized = Dulang sistem tidak dikesan. Tetingkap diminimumkan.
notice-reset-to-default = Nilai lalai dipulihkan
