settings-title = Parametrlər

settings-tab-general = Ümumi
settings-tab-drivers = { $os ->
    [windows] Drayverlər
   *[linux] İcazələr
}
settings-tab-integrations = İnteqrasiyalar
settings-tab-updates = Yeniləmələr və məlumatlar

settings-language-title = Dil
settings-language-desc = DSMaster interfeysinin dilini seçin
settings-language-system = Sistem dili

enum-theme-dark = Tünd
enum-theme-light = Açıq
enum-theme-system = Sistem

enum-appear-auto-white = Avtomatik (ağ)
enum-appear-auto-black = Avtomatik (qara)
enum-appear-ds-white = DS ağ
enum-appear-ds-black = DS qara
enum-appear-edge-white = Edge ağ
enum-appear-edge-black = Edge qara

settings-appearance-title = Görünüş
settings-appearance-subtitle = Rəng palitrası, vurğu rəngi, sistem mövzusu və bildirişlərdə oyun pultunun təsviri
settings-appearance-mode = Görünüş rejimi
settings-appearance-mode-desc = Tünd, açıq və ya sistem mövzusundan istifadə et
settings-palette-title = Rəng palitrası
settings-palette-desc = Hər kartda DSMaster-in həmin palitradakı görünüşü göstərilir.
settings-accent-title = Vurğu rəngi
settings-accent-default-tip = { $palette } palitrasının vurğu rəngindən ({ $accent }) istifadə et
settings-accent-lightbar = İşıq zolağı
settings-accent-lightbar-tip = Aktiv profilin işıq zolağının rəngini uyğun kontrastla istifadə et
settings-accent-desc-lightbar-active = Kontrastı tənzimlənmiş aktiv profilin işıq zolağı rəngi istifadə olunur
settings-accent-desc-lightbar-fallback = Palitranın standart rəngi istifadə olunur. İşıqlandırmada sabit və ya reaktiv rəngi aktiv edin.
settings-accent-desc-default = Aktiv palitranın vurğu rəngi istifadə olunur
settings-accent-desc-custom = Açarlara, sürgülərə, aktiv vərəqlərə və fokus çərçivələrinə tətbiq olunur
settings-popup-art-title = Bildirişlərdə oyun pultunun təsviri
settings-popup-art-desc = DualSense və ya Edge avtomatik aşkarlanır. Ağ, qara və ya konkret modeli seçə bilərsiniz.
settings-reduce-motion-title = Animasiyaları azalt
settings-reduce-motion-desc = İdarəetmə elementlərinin sürüşməsini, kartların tədricən görünməsini və keçid animasiyalarını söndürür

settings-startup-title = Başlanğıc və bildiriş sahəsi
settings-no-tray-title = Bildiriş sahəsi aşkarlanmadı
settings-no-tray-body = Pəncərəni bağladıqda DSMaster-dən çıxılacaq.
settings-work-bg-title = Arxa planda işlət
settings-work-bg-desc = Pəncərə bağlandıqda bildiriş sahəsində işləməyə davam edir
settings-start-min-title = Kiçildilmiş halda başlat
settings-start-min-desc = Başlanğıcda pəncərəni açmadan bildiriş sahəsində işləyir
settings-sep-batt-title = Ayrıca batareya nişanı
settings-hide-to-tray = Bildiriş sahəsinə yığ

settings-drivers-recheck = Yenidən yoxla
settings-drivers-finishing = Tamamlanır…
settings-drivers-refreshing = { $name } vəziyyəti yenilənir…
settings-drivers-installing-title = { $os ->
    [windows] Drayver quraşdırılır
   *[linux] İcazələr qurulur
}
settings-drivers-action-rec = Tövsiyə edilən əməl
settings-drivers-not-supported = Dəstəklənmir
settings-active-hw-title = Aktiv avadanlıq
settings-active-hw-desc = USB və ya Bluetooth vasitəsilə aşkarlanmış oyun pultları
settings-active-hw-none = Oyun pultu aşkarlanmadı
settings-active-hw-multi = { $count } qoşulub · { $model } ({ $transport })

settings-notif-title = Bildirişlər
settings-notif-test = Bildirişi sına
settings-notif-desktop-title = Masaüstü bildirişləri
settings-notif-desktop-desc = Oyun pultu qoşulanda, ayrılanda və ya batareyası zəifləyəndə bildiriş göstərir
settings-notif-custom-title = Fərdi üzən bildirişlər
settings-notif-sound-title = Fərdi bildiriş səsi
settings-notif-sound-desc = Oyun pultu bildirişi çıxanda fərdi bildiriş səsini səsləndir
settings-notif-vol-label = Bildirişin səs səviyyəsi
settings-notif-size-title = Fərdi bildirişin ölçüsü
settings-notif-size-desc = Cari miqyas: { $scale }%
settings-notif-conn-title = Qoşulma və ayrılma bildirişləri
settings-notif-conn-desc = DualSense qoşulanda və ya ayrılanda xəbər ver
settings-notif-low-title = Zəif batareya bildirişləri
settings-notif-low-desc = Batareya səviyyəsi müəyyən edilmiş həddə düşəndə xəbər ver

settings-integrations-title = İnteqrasiyalar (CemuHook və DSX modları)
settings-dsu-title = CemuHook / DSU serveri
settings-dsu-desc = Kalibrlənmiş giroskop və akselerometr məlumatlarını və toxunma paneli məlumatlarını emulyatorlara göndər (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] 127.0.0.1:{ $port } ünvanında dinlənilir · 1 müştəri
   *[other] 127.0.0.1:{ $port } ünvanında dinlənilir · { $clients } müştəri
}
settings-starting-on-port = { $port } portunda işə düşür
settings-dsx-title = DSX modları üçün UDP serveri
settings-dsx-desc = Oyun modlarının adaptiv tətikləri və LED-ləri idarə etməsi üçün DSX UDP portunu (6969) dinləyir
settings-dsx-state-active = Mod idarəetməsi aktivdir
settings-dsx-state-waiting = Modlar gözlənilir
settings-dsx-listening = 127.0.0.1:{ $port } ünvanında dinlənilir · { $state } ({ $packets } paket)
settings-dsx-reset-btn = Mod idarəetməsini sıfırla
settings-dsx-reset-notice = DSX mod idarəetməsi sıfırlandı

settings-updates-title = Yeniləmələr
settings-updates-checking = Yoxlanılır…
settings-updates-updating = Yenilənir…
settings-updates-check-now = İndi yoxla
settings-updates-ready = DSMaster v{ $version } hazırdır
settings-updates-verified = GitHub Releases SHA-256 yoxlama cəmləri ilə təsdiqlənib.
settings-updates-auto-title = Başlanğıcda yeniləmələri yoxla
settings-updates-auto-desc = GitHub Releases-də DSMaster-in yeni versiyalarını arxa planda yoxla
settings-updates-installed-title = Quraşdırılmış versiya
settings-updates-installed-desc = Mənbə: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Konfiqurasiya və məlumatlar
settings-config-subtitle = Profillər və tətbiq parametrləri cihazda TOML formatında saxlanılır
settings-config-open-folder = Konfiqurasiya qovluğunu aç
settings-config-open-failed = Qovluğu açmaq mümkün olmadı: { $err }
settings-config-reload = Diskdən yenidən yüklə
settings-config-reloaded = Konfiqurasiya yenidən yükləndi
settings-config-reset = Bütün parametrləri sıfırla
settings-config-reset-done = Standart parametrlər bərpa edildi

updater-available-notice = Yeniləmə mövcuddur: v{ $version }
updater-up-to-date = Yenidir
updater-up-to-date-notice = DSMaster v{ $version } son versiyadır
updater-downloading = DSMaster v{ $version } endirilir…
updater-verifying = v{ $version } üçün SHA-256 yoxlama cəmi təsdiqlənir…
updater-extracting = DSMaster v{ $version } arxivdən çıxarılır…
updater-failed = Yeniləmə alınmadı: { $err }
updater-phase-downloading = Endirilir…
updater-phase-verifying = Yoxlanılır…
updater-phase-extracting = Arxivdən çıxarılır…
updater-phase-restarting = Yenidən başladılır…
updater-phase-failed = Alınmadı

updater-checking-releases = GitHub Releases yoxlanılır…
