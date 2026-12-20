settings-title = Tetapan

settings-tab-general = Umum
settings-tab-drivers = { $os ->
    [windows] Pemacu
   *[linux] Kebenaran
}
settings-tab-integrations = Penyepaduan
settings-tab-updates = Kemas kini dan data

settings-language-title = Bahasa
settings-language-desc = Pilih bahasa paparan DSMaster
settings-language-system = Bahasa sistem

enum-theme-dark = Gelap
enum-theme-light = Cerah
enum-theme-system = Sistem

enum-appear-auto-white = Auto (putih)
enum-appear-auto-black = Auto (hitam)
enum-appear-ds-white = DS putih
enum-appear-ds-black = DS hitam
enum-appear-edge-white = Edge putih
enum-appear-edge-black = Edge hitam

settings-appearance-title = Penampilan
settings-appearance-subtitle = Palet warna, warna aksen, tema sistem dan imej alat kawalan pada pemberitahuan
settings-appearance-mode = Mod penampilan
settings-appearance-mode-desc = Pilih tema gelap, cerah atau ikut tema sistem
settings-palette-title = Palet warna
settings-palette-desc = Setiap kad mempratonton rupa DSMaster dalam palet tersebut.
settings-accent-title = Warna aksen
settings-accent-default-tip = Guna warna aksen lalai { $palette } ({ $accent })
settings-accent-lightbar = Bar cahaya
settings-accent-lightbar-tip = Guna warna bar cahaya profil aktif dengan kontras yang disesuaikan
settings-accent-desc-lightbar-active = Sepadan dengan warna bar cahaya profil aktif, dengan kontras yang dilaraskan
settings-accent-desc-lightbar-fallback = Menggunakan warna lalai palet. Dayakan warna bar cahaya statik atau reaktif dalam Pencahayaan.
settings-accent-desc-default = Menggunakan warna aksen palet aktif
settings-accent-desc-custom = Digunakan pada suis, peluncur, tab aktif dan garis fokus
settings-popup-art-title = Imej alat kawalan pada pemberitahuan
settings-popup-art-desc = Mengesan DualSense atau Edge secara automatik. Anda boleh memilih putih, hitam atau model tertentu.
settings-reduce-motion-title = Kurangkan animasi
settings-reduce-motion-desc = Nyahdayakan pergerakan kawalan, kemunculan kad berperingkat dan peralihan halus

settings-startup-title = Permulaan dan dulang sistem
settings-no-tray-title = Dulang sistem tidak dikesan
settings-no-tray-body = Menutup tetingkap akan menamatkan DSMaster.
settings-work-bg-title = Jalankan di latar belakang
settings-work-bg-desc = Kekal berjalan dalam dulang sistem selepas tetingkap ditutup
settings-start-min-title = Mula dalam keadaan diminimumkan
settings-start-min-desc = Lancar terus ke dulang sistem tanpa membuka tetingkap
settings-sep-batt-title = Ikon bateri berasingan
settings-hide-to-tray = Sembunyikan ke dulang sistem

settings-drivers-recheck = Semak semula
settings-drivers-finishing = Menyelesaikan…
settings-drivers-refreshing = Mengemas kini status { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Memasang pemacu
   *[linux] Menyediakan kebenaran
}
settings-drivers-action-rec = Tindakan disyorkan
settings-drivers-not-supported = Tidak disokong
settings-active-hw-title = Perkakasan aktif
settings-active-hw-desc = Alat kawalan yang dikesan melalui USB atau Bluetooth
settings-active-hw-none = Tiada alat kawalan dikesan
settings-active-hw-multi = { $count } disambungkan · { $model } ({ $transport })

settings-notif-title = Pemberitahuan
settings-notif-test = Uji pemberitahuan timbul
settings-notif-desktop-title = Pemberitahuan desktop
settings-notif-desktop-desc = Tunjukkan pemberitahuan apabila alat kawalan disambungkan, diputuskan atau baterinya lemah
settings-notif-custom-title = Pemberitahuan timbul tersuai
settings-notif-sound-title = Kesan bunyi pemberitahuan tersuai
settings-notif-sound-desc = Mainkan bunyi tersuai apabila pemberitahuan alat kawalan muncul
settings-notif-vol-label = Kelantangan bunyi pemberitahuan
settings-notif-size-title = Saiz pemberitahuan tersuai
settings-notif-size-desc = Skala semasa: { $scale }%
settings-notif-conn-title = Makluman sambungan dan pemutusan
settings-notif-conn-desc = Beritahu apabila DualSense disambungkan atau terputus
settings-notif-low-title = Makluman bateri lemah
settings-notif-low-desc = Beri amaran apabila aras bateri mencapai ambang bateri lemah

settings-integrations-title = Penyepaduan (CemuHook dan mod DSX)
settings-dsu-title = Pelayan CemuHook / DSU
settings-dsu-desc = Hantar data giroskop dan pecutan yang ditentukur serta data pad sentuh ke emulator (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Mendengar pada 127.0.0.1:{ $port } · 1 klien
   *[other] Mendengar pada 127.0.0.1:{ $port } · { $clients } klien
}
settings-starting-on-port = Bermula pada port { $port }
settings-dsx-title = Pelayan UDP untuk mod DSX
settings-dsx-desc = Dengar pada port UDP DSX (6969) supaya mod permainan dapat mengawal picu adaptif dan LED
settings-dsx-state-active = Kawalan mod aktif
settings-dsx-state-waiting = Menunggu mod
settings-dsx-listening = Mendengar pada 127.0.0.1:{ $port } · { $state } ({ $packets } paket)
settings-dsx-reset-btn = Tetapkan semula kawalan mod
settings-dsx-reset-notice = Kawalan mod DSX dibersihkan

settings-updates-title = Kemas kini
settings-updates-checking = Sedang menyemak…
settings-updates-updating = Mengemas kini…
settings-updates-check-now = Semak sekarang
settings-updates-ready = DSMaster v{ $version } sedia
settings-updates-verified = Disahkan menggunakan jumlah semak SHA-256 daripada GitHub Releases.
settings-updates-auto-title = Semak kemas kini semasa permulaan
settings-updates-auto-desc = Semak keluaran baharu DSMaster dalam GitHub Releases di latar belakang
settings-updates-installed-title = Versi dipasang
settings-updates-installed-desc = Sumber: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Konfigurasi dan data
settings-config-subtitle = Profil dan tetapan aplikasi disimpan secara setempat dalam format TOML
settings-config-open-folder = Buka folder konfigurasi
settings-config-open-failed = Gagal membuka folder: { $err }
settings-config-reload = Muat semula daripada cakera
settings-config-reloaded = Konfigurasi dimuat semula
settings-config-reset = Tetapkan semula semua tetapan
settings-config-reset-done = Tetapan lalai dipulihkan

updater-available-notice = Kemas kini tersedia: v{ $version }
updater-up-to-date = Terkini
updater-up-to-date-notice = DSMaster v{ $version } ialah versi terkini
updater-downloading = Memuat turun DSMaster v{ $version }…
updater-verifying = Mengesahkan jumlah semak SHA-256 bagi v{ $version }…
updater-extracting = Mengekstrak DSMaster v{ $version }…
updater-failed = Kemas kini gagal: { $err }
updater-phase-downloading = Memuat turun…
updater-phase-verifying = Mengesahkan…
updater-phase-extracting = Mengekstrak…
updater-phase-restarting = Memulakan semula…
updater-phase-failed = Gagal

updater-checking-releases = Menyemak GitHub Releases…
