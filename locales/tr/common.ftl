# Ortak metinler, öykünme modları, birimler ve işletim sistemine özel bildirimler

app-name = DSMaster

# Ortak eylemler
action-cancel = İptal
action-save = Kaydet
action-close = Kapat
action-apply = Uygula
action-reset = Sıfırla
action-delete = Sil
action-remove = Kaldır
action-add = Ekle
action-browse = Gözat
action-open = Aç
action-copy = Kopyala
action-copied = Kopyalandı
action-done = Bitti
action-confirm = Onayla
action-enable = Etkinleştir
action-disable = Devre Dışı Bırak
action-refresh = Yenile
action-retry = Tekrar Dene
action-dismiss = Kapat
action-dismiss-esc = Kapat (Esc)
action-disconnect = Bağlantıyı Kes
action-later = Daha Sonra
action-not-now = Şimdi Değil
action-import = İçe Aktar

# Ortak durumlar
state-on = Açık
state-off = Kapalı
state-enabled = Etkin
state-disabled = Devre Dışı
state-auto = Otomatik
state-none = Yok
state-default = Varsayılan
state-active = Etkin
state-ready = Hazır
state-idle = Boşta
state-connected = Bağlı
state-disconnected = Bağlı Değil
state-unknown = Bilinmiyor
state-charging = Şarj Oluyor

# Öykünme modları
emu-passthrough = Doğrudan
emu-off = Kapalı
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

# Ses yolları
audio-route-bt-audio = BT Ses
audio-route-bt-haptics = BT Titreşim
audio-route-headset = Kulaklık
audio-route-usb = USB Ses
audio-route-idle = Boşta

# İşletim sistemine özel bildirimler ve etiketler ($os: windows | linux | macos)
platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 algılanmadı — Sanal DualSense için vadimgrn/usbip-win2 kurun
    [macos] Sanal DualSense öykünmesi macOS'ta kullanılamaz — Doğrudan modunu kullanın
   *[linux] DualShock 4 veya DualSense öykünmesi için Ayarlar → Sistem izinleri bölümünden Sanal DualSense kurulumunu yapın
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus algılanmadı — Nefarius ViGEmBus kurun
    [macos] Sanal kontrolcü öykünmesi macOS'ta kullanılamaz — Doğrudan modunu kullanın
   *[linux] Xbox 360 kontrolcüsü öykünmesi için Ayarlar → Sistem izinleri bölümünden Sanal kontrolcüler kurulumunu yapın
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 üzerinden sanal bir USB DualSense öykün
   *[linux] Sanal bir DualSense öykün
}

platform-vds-tooltip-missing = { $os ->
    [windows] Kullanıcı tarafından kurulmuş usbip-win2 sürücüsü gerekir (vadimgrn/usbip-win2)
    [macos] macOS'ta kullanılamaz — Doğrudan modunu kullanın
   *[linux] İzin kurulumu gerekir — bkz. Ayarlar → Sistem izinleri
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide sürücüsü kurulu değil
    [macos] Fiziksel kontrolcüyü gizleme macOS'ta desteklenmiyor
   *[linux] Kontrolcüyü gizlemek için izin kurulumu gerekir — Ayarlar → Sistem izinleri bölümünü açın
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide hatası
   *[linux] Kontrolcü gizlenemedi
}

platform-cloak-tooltip-on = { $os ->
    [windows] Fiziksel DualSense HidHide ile gizlendi — görünür yapmak için tıklayın
   *[linux] Fiziksel DualSense oyunlardan ve uygulamalardan gizlendi — görünür yapmak için tıklayın
}

platform-cloak-tooltip-off = { $os ->
    [windows] Çift girdiyi önlemek için fiziksel DualSense'i HidHide ile gizle
    [macos] Fiziksel DualSense'i gizleme macOS'ta desteklenmiyor
   *[linux] Çift girdiyi önlemek için fiziksel DualSense'i oyunlardan gizle
}

platform-audio-device-card-title = { $os ->
    [windows] Windows ses aygıtı (Hoparlör ve Mikrofon)
    [macos] Sistem ses aygıtı (CoreAudio)
   *[linux] Sistem ses aygıtı (PipeWire / PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Sanal Windows ses uç noktalarını kaydetmek için usbip-win2 sürücüsü gereklidir.
    [macos] CoreAudio HAL eklentisi olmadan macOS'ta sanal sistem ses uç noktaları desteklenmez.
   *[linux] DualSense ses aygıtlarını oluşturmak için cihaz izinleri gereklidir.
}

platform-usb-mic-note = { $os ->
    [windows] USB üzerinden bağlı: kontrolcünün mikrofonu standart bir USB mikrofonudur. Windows Ses ayarlarında veya uygulamanızda giriş olarak "DualSense Wireless Controller" seçin. Yukarıdaki ölçer Bluetooth mikrofonunu gösterir.
    [macos] Kontrolcünün mikrofonunu USB üzerinden kullanmak için Sistem Ayarları → Ses veya uygulamanızda giriş aygıtı olarak "DualSense Wireless Controller" seçin.
   *[linux] Kontrolcünün mikrofonunu USB üzerinden kullanmak için ses ayarlarınızda veya uygulamanızda giriş aygıtı olarak "DualSense Wireless Controller" seçin.
}

platform-open-driver-settings = { $os ->
    [windows] Sürücü ayarlarını aç
   *[linux] İzin ayarlarını aç
}

platform-audio-cloak-warning = { $os ->
    [windows] Steam hayalet girdilerini tetiklemeden Bluetooth mikrofonunu etkinleştirmek için (sanal kontrolcü ile birlikte) HidHide gizlemeyi açın.
    [macos] DualSense mikrofonunu macOS Ses ayarlarında doğrudan kullanmak için USB üzerinden bağlayın.
   *[linux] Çift oyun girdisi olmadan Bluetooth mikrofonunu etkinleştirmek için (sanal kontrolcü ile birlikte) gizlemeyi açın. Steam Input yine de kontrolcüyü görebilir.
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows Ses ayarlarında Hoparlör uç noktası oluşturur
    [macos] Sanal hoparlör uç noktası (macOS'ta CoreAudio HAL eklentisi gerekir)
   *[linux] PipeWire / PulseAudio içinde DualSense hoparlör çıkışı oluşturur
}

platform-audio-mic-desc = { $os ->
    [windows] Windows Ses ayarlarında Mikrofon uç noktası oluşturur
    [macos] Sanal mikrofon uç noktası (macOS'ta CoreAudio HAL eklentisi gerekir)
   *[linux] PipeWire / PulseAudio içinde DualSense mikrofon girişi oluşturur
}

platform-sys-mic-badge = { $os ->
    [windows] Win Mik
    [macos] Mac Mik
   *[linux] Sis Mik
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Mikrofon tuşu Windows mikrofonunu kontrol eder
   *[linux] Mikrofon tuşu sistem mikrofonunu kontrol eder
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Varsayılan Windows mikrofonunun sesini aç/kapat ve turuncu Mikrofon LED'ini eşitle (özel Mikrofon Susturma atamasını devre dışı bırakır)
    [macos] Varsayılan macOS CoreAudio mikrofonunun sesini aç/kapat ve turuncu Mikrofon LED'ini eşitle (özel Mikrofon Susturma atamasını devre dışı bırakır)
   *[linux] Varsayılan PipeWire / PulseAudio mikrofonunun sesini aç/kapat ve turuncu Mikrofon LED'ini eşitle (özel Mikrofon Susturma atamasını devre dışı bırakır)
}

platform-sys-mic-locked-info = { $os ->
    [windows] Mikrofon Susturma şu anda Windows mikrofonunuzu kontrol ediyor — atamasını veya kısayolunu özelleştirmek için yukarıdaki "Mikrofon tuşu Windows mikrofonunu kontrol eder" seçeneğini kapatın
   *[linux] Mikrofon Susturma şu anda sistem mikrofonunuzu kontrol ediyor — atamasını veya kısayolunu özelleştirmek için yukarıdaki "Mikrofon tuşu sistem mikrofonunu kontrol eder" seçeneğini kapatın
}

platform-hotkey-record-prompt = { $os ->
    [windows] Herhangi bir tuşa basın… (Esc iptal eder)
   *[linux] Bu pencerede herhangi bir tuşa basın… (Esc iptal eder)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Adım tuşuna basın… (Esc iptal eder)
   *[linux] Bu pencerede adım tuşuna basın… (Esc iptal eder)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Yalnızca bir kontrolcü bağlıyken canlı pili ayrı bir tepsi simgesi olarak göster (bağlantı kesildiğinde otomatik gizlenmesi için bir kez sabitleyin)
    [macos] Yalnızca bir kontrolcü bağlıyken canlı pili ayrı bir menü çubuğu simgesi olarak göster
   *[linux] Yalnızca bir kontrolcü bağlıyken canlı pili ayrı bir tepsi simgesi olarak göster
}

platform-run-at-startup-title = { $os ->
    [windows] Windows başlangıcında çalıştır
   *[linux] Oturum açıldığında çalıştır
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows'ta oturum açıldığında DSMaster'ı otomatik başlat
    [macos] macOS'ta oturum açtığınızda DSMaster'ı otomatik başlat
   *[linux] Oturum açtığınızda DSMaster'ı otomatik başlat
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Başlangıç kayıt defteri hatası
    [macos] Oturum açma öğesi hatası
   *[linux] Otomatik başlatma hatası
}

platform-drivers-card-title = { $os ->
    [windows] Sistem sürücüleri
   *[linux] Sistem izinleri
}

platform-settings-subtitle = { $os ->
    [windows] Uygulama başlangıcı, bildirimler, entegrasyonlar, sistem sürücüleri ve yerel yapılandırma
   *[linux] Uygulama başlangıcı, bildirimler, entegrasyonlar, sistem izinleri ve yerel yapılandırma
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Erişilebilirlik
   *[linux] Sanal kontrolcüler
}

platform-vigem-row-desc = { $os ->
    [windows] Sanal Xbox 360 ve DualShock 4 kontrolcülerini öykünür
    [macos] Kontrolcü atamalarından fare, klavye ve medya tuşu girdisi göndermek için gereklidir
   *[linux] DSMaster'ın Xbox 360 kontrolcüsü, fare ve klavye öykünmesine izin verir
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Giriş İzleme
   *[linux] Kontrolcü erişimi
}

platform-hidhide-row-desc = { $os ->
    [windows] Çift girdiyi önlemek için fiziksel DualSense'i gizler
    [macos] USB ve Bluetooth üzerinden DualSense giriş raporlarını okumak için gereklidir
   *[linux] DSMaster'ın DualSense'i okumasına ve çift girdiyi önlemek için oyunlardan gizlemesine izin verir
}

platform-hidhide-row-desc-arm64 = Çift girdiyi önlemek için fiziksel DualSense'i gizler · manuel ARM64 kurulumu (rehberi açar)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Sanal kontrolcüler ve gizleme
   *[linux] Sanal DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense öykünmesi için sanal USB ana bilgisayarı · sıkı hile korumaları için Doğrudan modunu kullanın
    [macos] Sanal Xbox 360 / DS4 / DualSense öykünmesi ve gizleme macOS'ta kullanılamaz — yerel Doğrudan modunu kullanın
   *[linux] DSMaster'ın DualShock 4 veya DualSense öykünmesine izin verir · sıkı hile korumaları için Doğrudan modunu kullanın
}

platform-driver-install-button = { $os ->
    [windows] Kur
    [macos] Sistem Ayarlarını Aç
   *[linux] İzinleri kur
}

platform-driver-status-ok = { $os ->
    [windows] Kurulu
    [macos] İzin Verildi
   *[linux] Hazır
}

platform-driver-status-missing = { $os ->
    [windows] Eksik
    [macos] İzin Verilmedi
   *[linux] Erişim yok
}

platform-driver-phase-downloading = { $os ->
    [windows] İndiriliyor…
    [macos] Açılıyor…
   *[linux] Hazırlanıyor…
}

platform-driver-phase-running = { $os ->
    [windows] Kuruluyor…
    [macos] Açılıyor…
   *[linux] Yetkilendiriliyor…
}

platform-drivers-missing-hint = { $os ->
    [windows] Resmi kurulum programını çalıştırmak için eksik sürücünün yanındaki Kur düğmesine tıklayın
    [macos] Giriş İzleme ve Erişilebilirlik izinlerini vermek için Sistem Ayarlarını Aç'a tıklayın
   *[linux] DSMaster'a kontrolcü erişimi vermek için İzinleri kur'a tıklayın (parolanızı bir kez sorar)
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Sürücü durumu yenilendi
   *[linux] İzin durumu yenilendi
}

platform-custom-popup-desc = { $os ->
    [windows] Varsayılan Windows bildirimleri yerine modern kontrolcü açılır bildirimini kullan
    [macos] İsteğe bağlı bildirim sesiyle kontrolcü durum bildirimlerini göster
   *[linux] Standart masaüstü bildirimleri yerine modern kontrolcü açılır bildirimini kullan
}

platform-driver-install-started = { $os ->
    [windows] { $name } kurulumu indiriliyor...
    [macos] Sistem Ayarları açılıyor...
   *[linux] Cihaz izin kurulumu hazırlanıyor...
}

platform-driver-install-running = { $os ->
    [windows] { $name } kurulumu çalıştırılıyor...
    [macos] Sistem Ayarları'nda Gizlilik ve Güvenlik açılıyor...
   *[linux] Parolanız bekleniyor...
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } kuruldu — Xbox 360 / DS4'ü etkinleştirmek için DSMaster'ı yeniden başlatın
    [macos] Sistem Ayarları açıldı. İzni verin ve istenirse DSMaster'ı yeniden başlatın.
   *[linux] İzinler hazır. Uygulamak için kontrolcünüzü yeniden bağlayın.
}

platform-driver-installed = { $os ->
    [windows] { $name } kuruldu
    [macos] Sistem Ayarları açıldı. İzni verin ve istenirse DSMaster'ı yeniden başlatın.
   *[linux] İzinler hazır. Uygulamak için kontrolcünüzü yeniden bağlayın.
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } kurulumu kapandı — Yeniden Kontrol Et'e tıklayın veya istenirse bilgisayarı yeniden başlatın
    [macos] Sistem Ayarları açıldı — DSMaster için Giriş İzleme / Erişilebilirlik izni verin
   *[linux] Kurulum tamamlandı ancak erişim henüz etkin değil — kontrolcüyü yeniden bağlayın (veya oturumu kapatıp açın), ardından Yeniden Kontrol Et'e tıklayın
}

platform-driver-install-failed = { $os ->
    [windows] { $name } kurulumu başarısız: { $err }
   *[linux] İzin kurulumu başarısız: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Resmi { $name } kurulumu indiriliyor...
    [macos] Sistem Ayarları açılıyor...
   *[linux] İzin kurulumu hazırlanıyor...
}

platform-driver-footer-running = { $os ->
    [windows] Devam etmek için { $name } kurulum penceresini tamamlayın
    [macos] Sistem Ayarları → Gizlilik ve Güvenlik bölümünden DSMaster'ı etkinleştirin
   *[linux] Kurulumu tamamlamak için istemde parolanızı girin
}

action-select = Seç…
notice-tray-unavailable-minimized = Sistem tepsisi bulunamadı. Pencere küçültüldü.
notice-reset-to-default = Varsayılan değer geri yüklendi
