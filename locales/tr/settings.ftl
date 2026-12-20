# Ayarlar sayfası, görünüm, başlangıç/tepsi, bildirimler, sürücüler/izinler, entegrasyonlar ve güncellemeler

settings-title = Ayarlar

# Ayarlar sekmeleri
settings-tab-general = Genel
settings-tab-drivers = { $os ->
    [windows] Sürücüler
   *[linux] İzinler
}
settings-tab-integrations = Entegrasyonlar
settings-tab-updates = Güncellemeler ve veri

# Dil
settings-language-title = Dil
settings-language-desc = DSMaster arayüz dilini seçin
settings-language-system = Sistem Varsayılanı

# Tema ve Görünüm seçenekleri
enum-theme-dark = Koyu
enum-theme-light = Açık
enum-theme-system = Sistem

enum-appear-auto-white = Otomatik (Beyaz)
enum-appear-auto-black = Otomatik (Siyah)
enum-appear-ds-white = DS Beyaz
enum-appear-ds-black = DS Siyah
enum-appear-edge-white = Edge Beyaz
enum-appear-edge-black = Edge Siyah

# Görünüm kartı
settings-appearance-title = Görünüm
settings-appearance-subtitle = Renk paleti, vurgu rengi, sistem teması takibi ve açılır kontrolcü görseli
settings-appearance-mode = Görünüm modu
settings-appearance-mode-desc = Koyu, Açık arasında geçiş yapın veya işletim sisteminizi otomatik izleyin
settings-palette-title = Renk paleti
settings-palette-desc = Her kart DSMaster'ı o palette önizler.
settings-accent-title = Vurgu rengi
settings-accent-default-tip = { $palette } paletinin imza vurgusunu kullan ({ $accent })
settings-accent-lightbar = Işık çubuğu
settings-accent-lightbar-tip = Etkin profilinizin ışık çubuğu renginden kontrast güvenli bir vurgu rengi türet
settings-accent-desc-lightbar-active = Etkin profilinizin ışık çubuğu rengiyle eşleşiyor (kontrast ayarlı)
settings-accent-desc-lightbar-fallback = Palet varsayılanı kullanılıyor — Aydınlatma bölümünden sabit veya tepkisel bir ışık çubuğu rengi etkinleştirin
settings-accent-desc-default = Etkin paletin imza vurgu rengi kullanılıyor
settings-accent-desc-custom = Anahtarlar, kaydırıcılar, etkin sekmeler ve odak halkalarına uygulanır
settings-popup-art-title = Açılır bildirim kontrolcü görseli
settings-popup-art-desc = Otomatik, DualSense ile Edge'i algılar; Beyaz/Siyah seçin veya elle belirleyin
settings-reduce-motion-title = Hareketi azalt
settings-reduce-motion-desc = Kaydırma animasyonlarını, kart geçişlerini ve ince arayüz efektlerini devre dışı bırak

# Başlangıç ve tepsi kartı
settings-startup-title = Başlangıç ve tepsi
settings-no-tray-title = Sistem tepsisi algılanmadı
settings-no-tray-body = Pencereyi kapatmak DSMaster'ı tepsiye küçültmek yerine uygulamadan çıkar.
settings-work-bg-title = Arka planda çalış
settings-work-bg-desc = Pencere kapatıldığında sistem tepsisinde çalışmaya devam et
settings-start-min-title = Küçültülmüş başlat
settings-start-min-desc = Başlangıçta sessizce sistem tepsisinde açıl
settings-sep-batt-title = Ayrı pil tepsi simgesi
settings-hide-to-tray = Tepsiye küçült

# Sürücüler / İzinler sekmesi
settings-drivers-recheck = Yeniden Kontrol Et
settings-drivers-finishing = Tamamlanıyor…
settings-drivers-refreshing = { $name } durumu yenileniyor…
settings-drivers-installing-title = { $os ->
    [windows] Sürücü kuruluyor
   *[linux] İzinler kuruluyor
}
settings-drivers-action-rec = İşlem önerilir
settings-drivers-not-supported = Desteklenmiyor
settings-active-hw-title = Etkin donanım
settings-active-hw-desc = Şu anda USB veya Bluetooth üzerinden algılanan kontrolcüler
settings-active-hw-none = Algılanmadı
settings-active-hw-multi = { $count } bağlı · { $model } ({ $transport })

# Bildirimler kartı
settings-notif-title = Bildirimler
settings-notif-test = Bildirimi test et
settings-notif-desktop-title = Masaüstü bildirimleri
settings-notif-desktop-desc = Kontrolcüler bağlandığında, bağlantısı kesildiğinde veya pili azaldığında bildirim göster
settings-notif-custom-title = Özel açılır bildirimler
settings-notif-sound-title = Özel bildirim sesi
settings-notif-sound-desc = Kontrolcü açılır bildirimi göründüğünde özel bildirim sesini çal
settings-notif-vol-label = Bildirim sesi düzeyi
settings-notif-size-title = Özel bildirim boyutu
settings-notif-size-desc = Geçerli ölçek: %{ $scale }
settings-notif-conn-title = Bağlantı bildirimleri
settings-notif-conn-desc = DualSense bağlandığında veya bağlantısı kesildiğinde bildir
settings-notif-low-title = Düşük pil uyarıları
settings-notif-low-desc = Pil, düşük pil eşiğinize düştüğünde uyar

# Entegrasyonlar sekmesi
settings-integrations-title = Entegrasyonlar (CemuHook ve DSX Modları)
settings-dsu-title = CemuHook / DSU sunucusu
settings-dsu-desc = Kalibre edilmiş jiroskop, ivmeölçer ve dokunmatik yüzey verilerini öykünücülere aktar (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = 127.0.0.1:{ $port } dinleniyor · { $clients } istemci
settings-starting-on-port = :{ $port } portunda başlatılıyor
settings-dsx-title = DSX UDP mod sunucusu
settings-dsx-desc = Oyun modlarının uyarlanabilir tetikleri ve LED'leri kontrol edebilmesi için DSX UDP portunu (6969) dinle
settings-dsx-state-active = Mod geçersiz kılması etkin
settings-dsx-state-waiting = Modlar bekleniyor
settings-dsx-listening = 127.0.0.1:{ $port } dinleniyor · { $state } ({ $packets } paket)
settings-dsx-reset-btn = Mod geçersiz kılmasını sıfırla
settings-dsx-reset-notice = DSX mod geçersiz kılması temizlendi

# Güncellemeler ve veri sekmesi
settings-updates-title = Güncellemeler
settings-updates-checking = Kontrol ediliyor…
settings-updates-updating = Güncelleniyor…
settings-updates-check-now = Şimdi kontrol et
settings-updates-ready = DSMaster v{ $version } hazır
settings-updates-verified = GitHub Releases SHA-256 sağlama toplamlarıyla doğrulandı.
settings-updates-auto-title = Başlangıçta güncellemeleri kontrol et
settings-updates-auto-desc = Yeni DSMaster sürümleri için GitHub Releases'ı sessizce kontrol et
settings-updates-installed-title = Kurulu sürüm
settings-updates-installed-desc = Kaynak: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Yapılandırma ve veri
settings-config-subtitle = Profiller ve uygulama tercihleri yerel olarak TOML biçiminde kaydedilir
settings-config-open-folder = Yapılandırma klasörünü aç
settings-config-open-failed = Klasör açılamadı: { $err }
settings-config-reload = Diskten yeniden yükle
settings-config-reloaded = Yapılandırma yeniden yüklendi
settings-config-reset = Tüm ayarları sıfırla
settings-config-reset-done = Ayarlar varsayılanlara sıfırlandı

# Güncelleme durumu ve aşamaları
updater-available-notice = Güncelleme mevcut: v{ $version }
updater-up-to-date = Güncel
updater-up-to-date-notice = DSMaster v{ $version } güncel
updater-downloading = DSMaster v{ $version } indiriliyor…
updater-verifying = v{ $version } için SHA-256 sağlama toplamı doğrulanıyor…
updater-extracting = DSMaster v{ $version } çıkarılıyor…
updater-failed = Güncelleme başarısız: { $err }
updater-phase-downloading = İndiriliyor…
updater-phase-verifying = Doğrulanıyor…
updater-phase-extracting = Çıkarılıyor…
updater-phase-restarting = Yeniden başlatılıyor…
updater-phase-failed = Başarısız

updater-checking-releases = GitHub Releases kontrol ediliyor…
