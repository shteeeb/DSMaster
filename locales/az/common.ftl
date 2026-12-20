app-name = DSMaster

action-cancel = Ləğv et
action-save = Saxla
action-close = Bağla
action-apply = Tətbiq et
action-reset = Sıfırla
action-delete = Sil
action-remove = Çıxar
action-add = Əlavə et
action-browse = Gözdən keçir
action-open = Aç
action-copy = Kopyala
action-copied = Kopyalandı
action-done = Hazırdır
action-confirm = Təsdiqlə
action-enable = Aktiv et
action-disable = Deaktiv et
action-refresh = Yenilə
action-retry = Yenidən cəhd et
action-dismiss = Gizlət
action-dismiss-esc = Gizlət (Esc)
action-disconnect = Bağlantını kəs
action-later = Sonra
action-not-now = İndi yox
action-import = İdxal et

state-on = Açıq
state-off = Sönülü
state-enabled = Aktivdir
state-disabled = Deaktivdir
state-auto = Avtomatik
state-none = Yoxdur
state-default = Standart
state-active = Aktiv
state-ready = Hazır
state-idle = Gözləmədə
state-connected = Qoşulub
state-disconnected = Ayrılıb
state-unknown = Naməlum
state-charging = Doldurulur

emu-passthrough = Birbaşa bağlantı
emu-off = Sönülü
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Bluetooth səsi
audio-route-bt-haptics = Bluetooth toxunsal geribildirimi
audio-route-headset = Mikrofonlu qulaqlıq
audio-route-usb = USB səsi
audio-route-idle = Gözləmədə

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 aşkarlanmadı. Virtual DualSense üçün vadimgrn/usbip-win2 quraşdırın.
    [macos] Virtual DualSense emulyasiyası macOS-da yoxdur. Birbaşa bağlantıdan istifadə edin.
   *[linux] DualShock 4 və ya DualSense emulyasiyası üçün Parametrlər → Sistem icazələrində Virtual DualSense-i qurun.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus aşkarlanmadı. Nefarius ViGEmBus quraşdırın.
    [macos] Virtual oyun pultu emulyasiyası macOS-da yoxdur. Birbaşa bağlantıdan istifadə edin.
   *[linux] Xbox 360 oyun pultunu emulyasiya etmək üçün Parametrlər → Sistem icazələrində Virtual oyun pultlarını qurun.
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 vasitəsilə virtual USB DualSense-i emulyasiya et
   *[linux] Virtual DualSense-i emulyasiya et
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 (vadimgrn/usbip-win2) drayverinin əl ilə quraşdırılması tələb olunur
    [macos] macOS-da mövcud deyil. Birbaşa bağlantıdan istifadə edin.
   *[linux] Parametrlər → Sistem icazələrində lazımi icazələri qurun.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide drayveri quraşdırılmayıb
    [macos] macOS-da fiziki oyun pultunu gizlətmək mümkün deyil
   *[linux] Oyun pultunu gizlətmək üçün Parametrlər → Sistem icazələrində icazələri qurun.
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide xətası
   *[linux] Oyun pultu gizlədilə bilmədi
}

platform-cloak-tooltip-on = { $os ->
    [windows] Fiziki DualSense HidHide vasitəsilə gizlədilib. Göstərmək üçün klikləyin.
   *[linux] Fiziki DualSense oyunlardan və tətbiqlərdən gizlədilib. Göstərmək üçün klikləyin.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Təkrarlanan daxiletmənin qarşısını almaq üçün fiziki DualSense-i HidHide ilə gizlət
    [macos] macOS-da fiziki DualSense-i gizlətmək mümkün deyil
   *[linux] Təkrarlanan daxiletmənin qarşısını almaq üçün fiziki DualSense-i oyunlardan gizlət
}

platform-audio-device-card-title = { $os ->
    [windows] Windows səs cihazı (dinamik və mikrofon)
    [macos] Sistem səs cihazı (CoreAudio)
   *[linux] Sistem səs cihazı (PipeWire və ya PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Windows-da virtual səs cihazlarını qeydiyyatdan keçirmək üçün usbip-win2 drayveri tələb olunur.
    [macos] macOS-da virtual sistem səs cihazları yaratmaq üçün CoreAudio HAL qoşması tələb olunur.
   *[linux] DualSense səs cihazlarını yaratmaq üçün cihaz icazələri tələb olunur.
}

platform-usb-mic-note = { $os ->
    [windows] USB ilə qoşulduqda oyun pultunun mikrofonu adi USB mikrofonu kimi işləyir. Windows səs parametrlərində və ya tətbiqinizdə giriş kimi «DualSense Wireless Controller» seçin. Yuxarıdakı göstərici Bluetooth mikrofon səviyyəsini göstərir.
    [macos] Oyun pultunun mikrofonundan USB ilə istifadə etmək üçün Sistem parametrləri → Səs bölməsində və ya tətbiqdə giriş kimi «DualSense Wireless Controller» seçin.
   *[linux] Oyun pultunun mikrofonundan USB ilə istifadə etmək üçün səs parametrlərində və ya tətbiqdə giriş kimi «DualSense Wireless Controller» seçin.
}

platform-open-driver-settings = { $os ->
    [windows] Drayver parametrlərini aç
   *[linux] İcazə parametrlərini aç
}

platform-audio-cloak-warning = { $os ->
    [windows] Bluetooth mikrofonunu Steam-də arzuolunmaz daxiletmə olmadan istifadə etmək üçün HidHide ilə fiziki pultu gizlədin və virtual pultu aktivləşdirin.
    [macos] macOS səs parametrlərində DualSense mikrofonundan birbaşa istifadə etmək üçün USB ilə qoşun.
   *[linux] Bluetooth mikrofonundan oyunlarda təkrarlanan daxiletmə olmadan istifadə etmək üçün fiziki pultu gizlədin və virtual pultu aktivləşdirin. Steam Input pultu hələ də görə bilər.
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows səs parametrlərində dinamik çıxışını qeydiyyatdan keçirir
    [macos] Virtual dinamik çıxışı. macOS-da CoreAudio HAL qoşması tələb olunur.
   *[linux] PipeWire və ya PulseAudio-da DualSense dinamik çıxışı yaradır
}

platform-audio-mic-desc = { $os ->
    [windows] Windows səs parametrlərində mikrofon girişini qeydiyyatdan keçirir
    [macos] Virtual mikrofon girişi. macOS-da CoreAudio HAL qoşması tələb olunur.
   *[linux] PipeWire və ya PulseAudio-da DualSense mikrofon girişi yaradır
}

platform-sys-mic-badge = { $os ->
    [windows] Windows mikrofonu
    [macos] Mac mikrofonu
   *[linux] Sistem mikrofonu
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Mikrofon düyməsi Windows mikrofonunu idarə edir
   *[linux] Mikrofon düyməsi sistem mikrofonunu idarə edir
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows-un standart mikrofonunu səssizə alır və ya yenidən aktiv edir, narıncı LED-i sinxronlaşdırır. Səssizə alma düyməsinin fərdi təyinatı deaktiv olur.
    [macos] Standart CoreAudio mikrofonunu səssizə alır və ya yenidən aktiv edir, narıncı LED-i sinxronlaşdırır. Səssizə alma düyməsinin fərdi təyinatı deaktiv olur.
   *[linux] Standart PipeWire və ya PulseAudio mikrofonunu səssizə alır və ya yenidən aktiv edir, narıncı LED-i sinxronlaşdırır. Səssizə alma düyməsinin fərdi təyinatı deaktiv olur.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Səssizə alma düyməsi Windows mikrofonunu idarə edir. Düymənin təyinatını və ya qısayolunu dəyişmək üçün yuxarıdakı seçimi söndürün.
   *[linux] Səssizə alma düyməsi sistem mikrofonunu idarə edir. Düymənin təyinatını və ya qısayolunu dəyişmək üçün yuxarıdakı seçimi söndürün.
}

platform-hotkey-record-prompt = { $os ->
    [windows] İstənilən düyməni basın… (Esc ilə ləğv edin)
   *[linux] Bu pəncərədə istənilən düyməni basın… (Esc ilə ləğv edin)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Bu addımın düyməsini basın… (Esc ilə ləğv edin)
   *[linux] Bu pəncərədə bu addımın düyməsini basın… (Esc ilə ləğv edin)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Oyun pultu qoşulu olduğu müddətdə batareya səviyyəsini ayrıca bildiriş nişanı kimi göstərir. Pult ayrıldıqda avtomatik gizlətmək üçün nişanı bir dəfə bərkidin.
    [macos] Oyun pultu qoşulu olduğu müddətdə batareya səviyyəsini menyu panelində ayrıca nişan kimi göstərir.
   *[linux] Oyun pultu qoşulu olduğu müddətdə batareya səviyyəsini bildiriş sahəsində ayrıca nişan kimi göstərir.
}

platform-run-at-startup-title = { $os ->
    [windows] Windows başladıqda işə sal
   *[linux] Sistemə daxil olduqda işə sal
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows-a daxil olduqda DSMaster-i avtomatik başlat
    [macos] macOS-a daxil olduqda DSMaster-i avtomatik başlat
   *[linux] Sistemə daxil olduqda DSMaster-i avtomatik başlat
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Başlanğıc reyestri xətası
    [macos] Giriş elementi xətası
   *[linux] Avtomatik başlatma xətası
}

platform-drivers-card-title = { $os ->
    [windows] Sistem drayverləri
   *[linux] Sistem icazələri
}

platform-settings-subtitle = { $os ->
    [windows] Tətbiqin başlanğıcı, bildirişlər, inteqrasiyalar, sistem drayverləri və yerli konfiqurasiya
   *[linux] Tətbiqin başlanğıcı, bildirişlər, inteqrasiyalar, sistem icazələri və yerli konfiqurasiya
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Əlçatanlıq
   *[linux] Virtual oyun pultları
}

platform-vigem-row-desc = { $os ->
    [windows] Virtual Xbox 360 və DualShock 4 oyun pultlarını emulyasiya edir
    [macos] Pultdan siçan, klaviatura və media düyməsi əmrlərini göndərmək üçün tələb olunur
   *[linux] Xbox 360 oyun pultu, siçan və klaviaturanı emulyasiya etməyə imkan verir
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Daxiletmə monitorinqi
   *[linux] Oyun pultuna giriş
}

platform-hidhide-row-desc = { $os ->
    [windows] Təkrarlanan daxiletmənin qarşısını almaq üçün fiziki DualSense-i gizlədir
    [macos] DualSense məlumatlarını USB və Bluetooth üzərindən oxumaq üçün tələb olunur
   *[linux] DSMaster-ə DualSense məlumatlarını oxumağa və onu oyunlardan gizlətməyə imkan verir
}

platform-hidhide-row-desc-arm64 = Təkrarlanan daxiletmənin qarşısını almaq üçün fiziki DualSense-i gizlədir · ARM64-də əl ilə quraşdırma (təlimatı açır)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Virtual oyun pultları və gizlətmə
   *[linux] Virtual DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense emulyasiyası üçün virtual USB hostu · Sərt antiçit sistemlərində birbaşa bağlantıdan istifadə edin
    [macos] macOS-da Xbox 360, DS4 və DualSense emulyasiyası və pultu gizlətmə mövcud deyil. Birbaşa bağlantıdan istifadə edin.
   *[linux] DualShock 4 və ya DualSense emulyasiyasına imkan verir · Sərt antiçit sistemlərində birbaşa bağlantıdan istifadə edin
}

platform-driver-install-button = { $os ->
    [windows] Quraşdır
    [macos] Sistem parametrlərini aç
   *[linux] İcazələri qur
}

platform-driver-status-ok = { $os ->
    [windows] Quraşdırılıb
    [macos] Verilib
   *[linux] Hazırdır
}

platform-driver-status-missing = { $os ->
    [windows] Quraşdırılmayıb
    [macos] Verilməyib
   *[linux] Giriş yoxdur
}

platform-driver-phase-downloading = { $os ->
    [windows] Endirilir…
    [macos] Açılır…
   *[linux] Hazırlanır…
}

platform-driver-phase-running = { $os ->
    [windows] Quraşdırılır…
    [macos] Açılır…
   *[linux] İcazə alınır…
}

platform-drivers-missing-hint = { $os ->
    [windows] Çatışmayan drayverin rəsmi quraşdırıcısını işə salmaq üçün Quraşdır düyməsini seçin
    [macos] Sistem parametrlərini açın və DSMaster üçün Daxiletmə monitorinqi və Əlçatanlıq icazələrini verin
   *[linux] DSMaster-ə oyun pultuna giriş vermək üçün icazələri qurun. Parol yalnız bir dəfə soruşulacaq.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Drayverlərin vəziyyəti yeniləndi
   *[linux] İcazələrin vəziyyəti yeniləndi
}

platform-custom-popup-desc = { $os ->
    [windows] Standart Windows bildirişlərinin yerinə DSMaster-in üzən bildirişlərini göstər
    [macos] İstəyə görə səsli oyun pultu bildirişlərini göstər
   *[linux] Standart masaüstü bildirişlərinin yerinə DSMaster-in üzən bildirişlərini göstər
}

platform-driver-install-started = { $os ->
    [windows] { $name } quraşdırıcısı endirilir…
    [macos] Sistem parametrləri açılır…
   *[linux] Cihaz icazələrinin qurulması hazırlanır…
}

platform-driver-install-running = { $os ->
    [windows] { $name } quraşdırıcısı işə salınır…
    [macos] Sistem parametrlərində Məxfilik və təhlükəsizlik açılır…
   *[linux] Parolunuz gözlənilir…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } quraşdırıldı. Xbox 360 və DS4-ü aktivləşdirmək üçün DSMaster-i yenidən başladın.
    [macos] Sistem parametrləri açıldı. İcazə verin və tələb olunarsa DSMaster-i yenidən başladın.
   *[linux] İcazələr hazırdır. Tətbiq etmək üçün oyun pultunu yenidən qoşun.
}

platform-driver-installed = { $os ->
    [windows] { $name } quraşdırıldı
    [macos] Sistem parametrləri açıldı. İcazə verin və tələb olunarsa DSMaster-i yenidən başladın.
   *[linux] İcazələr hazırdır. Tətbiq etmək üçün oyun pultunu yenidən qoşun.
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } quraşdırıcısı bağlandı. Yenidən yoxlayın və ya tələb olunarsa kompüteri yenidən başladın.
    [macos] Sistem parametrləri açıldı. DSMaster-ə Daxiletmə monitorinqi və Əlçatanlıq icazələrini verin.
   *[linux] Quraşdırma bitdi, lakin giriş hələ aktiv deyil. Oyun pultunu yenidən qoşun və ya sistemə yenidən daxil olun, sonra yenidən yoxlayın.
}

platform-driver-install-failed = { $os ->
    [windows] { $name } quraşdırılmadı: { $err }
   *[linux] İcazələri qurmaq mümkün olmadı: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name } üçün rəsmi quraşdırıcı endirilir…
    [macos] Sistem parametrləri açılır…
   *[linux] İcazələrin qurulması hazırlanır…
}

platform-driver-footer-running = { $os ->
    [windows] Davam etmək üçün { $name } quraşdırmasını tamamlayın
    [macos] Sistem parametrləri → Məxfilik və təhlükəsizlik bölməsində DSMaster-i aktivləşdirin
   *[linux] Quraşdırmanı bitirmək üçün tələb ediləndə parolunuzu daxil edin
}

action-select = Seç…
notice-tray-unavailable-minimized = Bildiriş sahəsi aşkarlanmadı. Pəncərə kiçildildi.
notice-reset-to-default = Standart dəyər bərpa edildi
