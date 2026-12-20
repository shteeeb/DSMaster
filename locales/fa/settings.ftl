settings-title = تنظیمات

settings-tab-general = عمومی
settings-tab-drivers = { $os ->
    [windows] درایورها
   *[linux] مجوزها
}
settings-tab-integrations = یکپارچه‌سازی‌ها
settings-tab-updates = به‌روزرسانی و داده‌ها

settings-language-title = زبان
settings-language-desc = زبان نمایش DSMaster را انتخاب کنید
settings-language-system = زبان سیستم

enum-theme-dark = تیره
enum-theme-light = روشن
enum-theme-system = طبق سیستم

enum-appear-auto-white = خودکار (سفید)
enum-appear-auto-black = خودکار (سیاه)
enum-appear-ds-white = DS سفید
enum-appear-ds-black = DS سیاه
enum-appear-edge-white = Edge سفید
enum-appear-edge-black = Edge سیاه

settings-appearance-title = ظاهر
settings-appearance-subtitle = پالت، رنگ تأکیدی، پیروی از پوستهٔ سیستم و تصویر دسته در اعلان‌ها
settings-appearance-mode = حالت نمایش
settings-appearance-mode-desc = پوستهٔ تیره، روشن یا پوستهٔ سیستم را انتخاب کنید
settings-palette-title = پالت رنگ
settings-palette-desc = هر کارت نمایی از DSMaster با همان پالت را نشان می‌دهد.
settings-accent-title = رنگ تأکیدی
settings-accent-default-tip = از رنگ تأکیدی { $palette } ‏({ $accent }) استفاده کن
settings-accent-lightbar = نوار نور
settings-accent-lightbar-tip = از رنگ نوار نور پروفایل فعال با کنتراست مناسب استفاده کن
settings-accent-desc-lightbar-active = رنگ نوار نور پروفایل فعال با کنتراست تنظیم‌شده استفاده می‌شود
settings-accent-desc-lightbar-fallback = رنگ پیش‌فرض پالت استفاده می‌شود. در بخش نورپردازی، رنگ ثابت یا واکنشی نوار نور را فعال کنید.
settings-accent-desc-default = از رنگ تأکیدی پالت فعال استفاده می‌شود
settings-accent-desc-custom = روی کلیدها، لغزنده‌ها، زبانهٔ فعال و کادر تمرکز اعمال می‌شود
settings-popup-art-title = تصویر دسته در اعلان
settings-popup-art-desc = DualSense یا Edge را خودکار تشخیص می‌دهد. می‌توانید سفید، سیاه یا مدل دلخواه را انتخاب کنید.
settings-reduce-motion-title = کاهش پویانمایی
settings-reduce-motion-desc = حرکت کنترل‌ها، نمایش پیاپی کارت‌ها و گذارهای ظریف رابط را خاموش می‌کند

settings-startup-title = راه‌اندازی و ناحیهٔ اعلان‌ها
settings-no-tray-title = ناحیهٔ اعلان‌ها پیدا نشد
settings-no-tray-body = با بستن پنجره، DSMaster بسته می‌شود.
settings-work-bg-title = اجرا در پس‌زمینه
settings-work-bg-desc = پس از بستن پنجره، در ناحیهٔ اعلان‌ها به اجرا ادامه می‌دهد
settings-start-min-title = اجرا در حالت کوچک‌شده
settings-start-min-desc = در هنگام راه‌اندازی مستقیماً در ناحیهٔ اعلان‌ها و بدون باز کردن پنجره اجرا می‌شود
settings-sep-batt-title = نماد جداگانهٔ باتری
settings-hide-to-tray = پنهان کردن در ناحیهٔ اعلان‌ها

settings-drivers-recheck = دوباره بررسی کن
settings-drivers-finishing = در حال تکمیل…
settings-drivers-refreshing = در حال به‌روزرسانی وضعیت { $name }…
settings-drivers-installing-title = { $os ->
    [windows] در حال نصب درایور
   *[linux] در حال تنظیم مجوزها
}
settings-drivers-action-rec = اقدام توصیه‌شده
settings-drivers-not-supported = پشتیبانی نمی‌شود
settings-active-hw-title = سخت‌افزار فعال
settings-active-hw-desc = دسته‌های شناسایی‌شده از طریق USB یا بلوتوث
settings-active-hw-none = دسته‌ای پیدا نشد
settings-active-hw-multi = { $count } متصل · { $model } ‏({ $transport })

settings-notif-title = اعلان‌ها
settings-notif-test = آزمایش اعلان بازشو
settings-notif-desktop-title = اعلان‌های دسکتاپ
settings-notif-desktop-desc = هنگام وصل شدن، قطع شدن یا کم شدن شارژ دسته‌ها اعلان نشان می‌دهد
settings-notif-custom-title = اعلان‌های بازشوی سفارشی
settings-notif-sound-title = صدای اعلان سفارشی
settings-notif-sound-desc = وقتی اعلان دسته ظاهر شود صدای انتخاب‌شده را پخش می‌کند
settings-notif-vol-label = بلندی صدای اعلان
settings-notif-size-title = اندازهٔ اعلان سفارشی
settings-notif-size-desc = مقیاس فعلی: { $scale }٪
settings-notif-conn-title = اعلان اتصال و قطع اتصال
settings-notif-conn-desc = هنگام وصل یا قطع شدن DualSense اعلان بده
settings-notif-low-title = هشدار کمبود شارژ باتری
settings-notif-low-desc = وقتی باتری به حد کم‌شارژی رسید هشدار بده

settings-integrations-title = یکپارچه‌سازی‌ها (CemuHook و مادهای DSX)
settings-dsu-title = سرور CemuHook / DSU
settings-dsu-desc = داده‌های کالیبره‌شدهٔ ژیروسکوپ و شتاب‌سنج و داده‌های صفحهٔ لمسی را به شبیه‌سازها (Cemu، Dolphin، Ryujinx، RPCS3) می‌فرستد
settings-dsu-listening = { $clients ->
    [one] در حال دریافت در ‎127.0.0.1:{ $port }‎ · ۱ کارخواه
   *[other] در حال دریافت در ‎127.0.0.1:{ $port }‎ · { $clients } کارخواه
}
settings-starting-on-port = در حال شروع روی درگاه { $port }
settings-dsx-title = سرور UDP مادهای DSX
settings-dsx-desc = روی درگاه UDP برنامهٔ DSX ‏(6969) منتظر می‌ماند تا مادهای بازی ماشه‌های تطبیقی و چراغ‌ها را کنترل کنند
settings-dsx-state-active = کنترل ماد فعال است
settings-dsx-state-waiting = منتظر مادها
settings-dsx-listening = در حال دریافت در ‎127.0.0.1:{ $port }‎ · { $state } ‏({ $packets } بسته)
settings-dsx-reset-btn = برداشتن کنترل ماد
settings-dsx-reset-notice = کنترل ماد DSX برداشته شد

settings-updates-title = به‌روزرسانی‌ها
settings-updates-checking = در حال بررسی…
settings-updates-updating = در حال به‌روزرسانی…
settings-updates-check-now = اکنون بررسی کن
settings-updates-ready = DSMaster v{ $version } آماده است
settings-updates-verified = با چک‌سام SHA-256 از GitHub Releases تأیید شده است.
settings-updates-auto-title = بررسی به‌روزرسانی‌ها هنگام راه‌اندازی
settings-updates-auto-desc = نسخه‌های تازهٔ DSMaster را در GitHub Releases در پس‌زمینه بررسی می‌کند
settings-updates-installed-title = نسخهٔ نصب‌شده
settings-updates-installed-desc = منبع: GitHub Releases ‏(tassak-dozu/DSMaster)

settings-config-title = پیکربندی و داده‌ها
settings-config-subtitle = پروفایل‌ها و تنظیمات برنامه در دستگاه به قالب TOML ذخیره می‌شوند
settings-config-open-folder = باز کردن پوشهٔ پیکربندی
settings-config-open-failed = پوشه باز نشد: { $err }
settings-config-reload = بارگذاری دوباره از دیسک
settings-config-reloaded = پیکربندی دوباره بارگذاری شد
settings-config-reset = بازنشانی همهٔ تنظیمات
settings-config-reset-done = تنظیمات به حالت پیش‌فرض برگشت

updater-available-notice = به‌روزرسانی موجود است: v{ $version }
updater-up-to-date = به‌روز
updater-up-to-date-notice = DSMaster v{ $version } به‌روز است
updater-downloading = در حال دانلود DSMaster v{ $version }…
updater-verifying = در حال تأیید چک‌سام SHA-256 نسخهٔ v{ $version }…
updater-extracting = در حال استخراج DSMaster v{ $version }…
updater-failed = به‌روزرسانی ناموفق بود: { $err }
updater-phase-downloading = در حال دانلود…
updater-phase-verifying = در حال تأیید…
updater-phase-extracting = در حال استخراج…
updater-phase-restarting = در حال اجرای دوباره…
updater-phase-failed = ناموفق

updater-checking-releases = در حال بررسی GitHub Releases…
