app-name = DSMaster

action-cancel = لغو
action-save = ذخیره
action-close = بستن
action-apply = اعمال
action-reset = بازنشانی
action-delete = حذف
action-remove = برداشتن
action-add = افزودن
action-browse = مرور
action-open = باز کردن
action-copy = کپی
action-copied = کپی شد
action-done = انجام شد
action-confirm = تأیید
action-enable = فعال کردن
action-disable = غیرفعال کردن
action-refresh = تازه‌سازی
action-retry = تلاش دوباره
action-dismiss = رد کردن
action-dismiss-esc = رد کردن (Esc)
action-disconnect = قطع اتصال
action-later = بعداً
action-not-now = فعلاً نه
action-import = وارد کردن

state-on = روشن
state-off = خاموش
state-enabled = فعال شده
state-disabled = غیرفعال شده
state-auto = خودکار
state-none = هیچ‌کدام
state-default = پیش‌فرض
state-active = فعال
state-ready = آماده
state-idle = بی‌کار
state-connected = متصل
state-disconnected = قطع شده
state-unknown = ناشناخته
state-charging = در حال شارژ

emu-passthrough = اتصال مستقیم
emu-off = خاموش
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = صدای بلوتوث
audio-route-bt-haptics = بازخورد لمسی بلوتوث
audio-route-headset = هدست
audio-route-usb = صدای USB
audio-route-idle = بی‌کار

platform-vds-missing-notice = { $os ->
    [windows] درایور usbip-win2 پیدا نشد. برای استفاده از DualSense مجازی، vadimgrn/usbip-win2 را نصب کنید.
    [macos] شبیه‌سازی DualSense در macOS در دسترس نیست. از اتصال مستقیم استفاده کنید.
   *[linux] برای شبیه‌سازی DualShock 4 یا DualSense، گزینهٔ DualSense مجازی را در تنظیمات ← مجوزهای سیستم پیکربندی کنید.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus پیدا نشد. Nefarius ViGEmBus را نصب کنید.
    [macos] شبیه‌سازی دسته در macOS در دسترس نیست. از اتصال مستقیم استفاده کنید.
   *[linux] برای شبیه‌سازی دستهٔ Xbox 360، گزینهٔ دسته‌های مجازی را در تنظیمات ← مجوزهای سیستم پیکربندی کنید.
}

platform-vds-tooltip-ready = { $os ->
    [windows] شبیه‌سازی DualSense مجازی USB از طریق usbip-win2
   *[linux] شبیه‌سازی DualSense مجازی
}

platform-vds-tooltip-missing = { $os ->
    [windows] به نصب دستی درایور usbip-win2 ‏(vadimgrn/usbip-win2) نیاز دارد
    [macos] در macOS در دسترس نیست. از اتصال مستقیم استفاده کنید.
   *[linux] مجوزها را در تنظیمات ← مجوزهای سیستم پیکربندی کنید.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] درایور HidHide نصب نشده است
    [macos] macOS از پنهان کردن دستهٔ فیزیکی پشتیبانی نمی‌کند
   *[linux] برای پنهان کردن دسته، مجوزها را در تنظیمات ← مجوزهای سیستم پیکربندی کنید.
}

platform-cloak-error-prefix = { $os ->
    [windows] خطای HidHide
   *[linux] دسته پنهان نشد
}

platform-cloak-tooltip-on = { $os ->
    [windows] DualSense فیزیکی از طریق HidHide پنهان شده است. برای نمایش دوباره کلیک کنید.
   *[linux] DualSense فیزیکی از بازی‌ها و برنامه‌ها پنهان است. برای نمایش دوباره کلیک کنید.
}

platform-cloak-tooltip-off = { $os ->
    [windows] برای جلوگیری از ورودی تکراری، DualSense فیزیکی را با HidHide پنهان کنید
    [macos] macOS از پنهان کردن DualSense فیزیکی پشتیبانی نمی‌کند
   *[linux] برای جلوگیری از ورودی تکراری، DualSense فیزیکی را از بازی‌ها پنهان کنید
}

platform-audio-device-card-title = { $os ->
    [windows] دستگاه صدای ویندوز (بلندگو و میکروفون)
    [macos] دستگاه صدای سیستم (CoreAudio)
   *[linux] دستگاه صدای سیستم (PipeWire یا PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] برای ثبت دستگاه‌های صدای مجازی در ویندوز، درایور usbip-win2 لازم است.
    [macos] برای ایجاد دستگاه‌های صدای مجازی در macOS، افزونهٔ CoreAudio HAL لازم است.
   *[linux] برای ایجاد دستگاه‌های صدای DualSense، مجوزهای دستگاه لازم است.
}

platform-usb-mic-note = { $os ->
    [windows] هنگام اتصال از طریق USB، میکروفون دسته مثل یک میکروفون عادی USB کار می‌کند. در تنظیمات صدای ویندوز یا برنامهٔ خود «DualSense Wireless Controller» را به‌عنوان ورودی انتخاب کنید. نشانگر بالا مربوط به میکروفون بلوتوث است.
    [macos] برای استفاده از میکروفون دسته از طریق USB، «DualSense Wireless Controller» را به‌عنوان ورودی در تنظیمات سیستم ← صدا یا در برنامهٔ خود انتخاب کنید.
   *[linux] برای استفاده از میکروفون دسته از طریق USB، «DualSense Wireless Controller» را به‌عنوان ورودی در تنظیمات صدا یا برنامهٔ خود انتخاب کنید.
}

platform-open-driver-settings = { $os ->
    [windows] باز کردن تنظیمات درایورها
   *[linux] باز کردن تنظیمات مجوزها
}

platform-audio-cloak-warning = { $os ->
    [windows] برای استفاده از میکروفون بلوتوث بدون ورودی ناخواسته در Steam، دستهٔ فیزیکی را با HidHide پنهان کنید و یک دستهٔ مجازی فعال کنید.
    [macos] از طریق USB وصل شوید تا میکروفون DualSense را مستقیماً در تنظیمات صدای macOS استفاده کنید.
   *[linux] برای استفاده از میکروفون بلوتوث بدون ورودی تکراری در بازی‌ها، دستهٔ فیزیکی را پنهان کنید و یک دستهٔ مجازی فعال کنید. ممکن است Steam Input همچنان دسته را ببیند.
}

platform-audio-speaker-desc = { $os ->
    [windows] خروجی بلندگو را در تنظیمات صدای ویندوز ثبت می‌کند
    [macos] خروجی بلندگوی مجازی. در macOS به افزونهٔ CoreAudio HAL نیاز دارد.
   *[linux] در PipeWire یا PulseAudio خروجی بلندگوی DualSense ایجاد می‌کند
}

platform-audio-mic-desc = { $os ->
    [windows] ورودی میکروفون را در تنظیمات صدای ویندوز ثبت می‌کند
    [macos] ورودی میکروفون مجازی. در macOS به افزونهٔ CoreAudio HAL نیاز دارد.
   *[linux] در PipeWire یا PulseAudio ورودی میکروفون DualSense ایجاد می‌کند
}

platform-sys-mic-badge = { $os ->
    [windows] میکروفون ویندوز
    [macos] میکروفون مک
   *[linux] میکروفون سیستم
}

platform-sys-mic-toggle-title = { $os ->
    [windows] دکمهٔ میکروفون، میکروفون ویندوز را کنترل می‌کند
   *[linux] دکمهٔ میکروفون، میکروفون سیستم را کنترل می‌کند
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] میکروفون پیش‌فرض ویندوز را قطع یا وصل می‌کند و چراغ نارنجی را هماهنگ می‌کند. تخصیص سفارشی دکمهٔ قطع صدا غیرفعال می‌شود.
    [macos] میکروفون پیش‌فرض CoreAudio را قطع یا وصل می‌کند و چراغ نارنجی را هماهنگ می‌کند. تخصیص سفارشی دکمهٔ قطع صدا غیرفعال می‌شود.
   *[linux] میکروفون پیش‌فرض PipeWire یا PulseAudio را قطع یا وصل می‌کند و چراغ نارنجی را هماهنگ می‌کند. تخصیص سفارشی دکمهٔ قطع صدا غیرفعال می‌شود.
}

platform-sys-mic-locked-info = { $os ->
    [windows] دکمهٔ قطع صدا، میکروفون ویندوز را کنترل می‌کند. برای تغییر تخصیص یا میان‌بر، گزینهٔ بالا را خاموش کنید.
   *[linux] دکمهٔ قطع صدا، میکروفون سیستم را کنترل می‌کند. برای تغییر تخصیص یا میان‌بر، گزینهٔ بالا را خاموش کنید.
}

platform-hotkey-record-prompt = { $os ->
    [windows] یک کلید فشار دهید… (Esc برای لغو)
   *[linux] در این پنجره یک کلید فشار دهید… (Esc برای لغو)
}

platform-macro-step-record-prompt = { $os ->
    [windows] کلید این مرحله را فشار دهید… (Esc برای لغو)
   *[linux] در این پنجره کلید این مرحله را فشار دهید… (Esc برای لغو)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] هنگامی که دسته متصل است، شارژ باتری را با نمادی جداگانه نشان می‌دهد. نماد را یک‌بار سنجاق کنید تا با قطع اتصال پنهان شود.
    [macos] هنگامی که دسته متصل است، شارژ باتری را با نمادی جداگانه در نوار منو نشان می‌دهد.
   *[linux] هنگامی که دسته متصل است، شارژ باتری را با نمادی جداگانه در ناحیهٔ اعلان‌ها نشان می‌دهد.
}

platform-run-at-startup-title = { $os ->
    [windows] اجرا هنگام راه‌اندازی ویندوز
   *[linux] اجرا هنگام ورود به سیستم
}

platform-run-at-startup-desc = { $os ->
    [windows] DSMaster را هنگام ورود به ویندوز خودکار اجرا می‌کند
    [macos] DSMaster را هنگام ورود به macOS خودکار اجرا می‌کند
   *[linux] DSMaster را هنگام ورود به سیستم خودکار اجرا می‌کند
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] خطای رجیستری راه‌اندازی
    [macos] خطای مورد ورود
   *[linux] خطای اجرای خودکار
}

platform-drivers-card-title = { $os ->
    [windows] درایورهای سیستم
   *[linux] مجوزهای سیستم
}

platform-settings-subtitle = { $os ->
    [windows] راه‌اندازی، اعلان‌ها، یکپارچه‌سازی‌ها، درایورهای سیستم و پیکربندی محلی
   *[linux] راه‌اندازی، اعلان‌ها، یکپارچه‌سازی‌ها، مجوزهای سیستم و پیکربندی محلی
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] دسترس‌پذیری
   *[linux] دسته‌های مجازی
}

platform-vigem-row-desc = { $os ->
    [windows] دسته‌های مجازی Xbox 360 و DualShock 4 را شبیه‌سازی می‌کند
    [macos] برای ارسال فرمان‌های ماوس، صفحه‌کلید و کلیدهای رسانه از دسته لازم است
   *[linux] شبیه‌سازی دستهٔ Xbox 360، ماوس و صفحه‌کلید را ممکن می‌کند
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] پایش ورودی
   *[linux] دسترسی به دسته
}

platform-hidhide-row-desc = { $os ->
    [windows] DualSense فیزیکی را پنهان می‌کند تا ورودی تکراری ایجاد نشود
    [macos] برای خواندن ورودی DualSense از طریق USB و بلوتوث لازم است
   *[linux] به DSMaster اجازه می‌دهد ورودی DualSense را بخواند و دسته را از بازی‌ها پنهان کند تا ورودی تکراری ایجاد نشود
}

platform-hidhide-row-desc-arm64 = DualSense فیزیکی را پنهان می‌کند تا ورودی تکراری ایجاد نشود · نصب دستی ARM64 (راهنما را باز می‌کند)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] دسته‌های مجازی و پنهان‌سازی
   *[linux] DualSense مجازی
}

platform-vds-row-desc = { $os ->
    [windows] میزبان USB مجازی برای شبیه‌سازی DualSense. در بازی‌هایی با سامانهٔ ضدتقلب سخت‌گیرانه، از اتصال مستقیم استفاده کنید.
    [macos] شبیه‌سازی Xbox 360، ‏DS4 یا DualSense و پنهان‌سازی دسته در macOS پشتیبانی نمی‌شود. از اتصال مستقیم استفاده کنید.
   *[linux] شبیه‌سازی DualShock 4 یا DualSense را ممکن می‌کند. در بازی‌هایی با سامانهٔ ضدتقلب سخت‌گیرانه، از اتصال مستقیم استفاده کنید.
}

platform-driver-install-button = { $os ->
    [windows] نصب
    [macos] باز کردن تنظیمات سیستم
   *[linux] تنظیم مجوزها
}

platform-driver-status-ok = { $os ->
    [windows] نصب شده
    [macos] اعطا شده
   *[linux] آماده
}

platform-driver-status-missing = { $os ->
    [windows] نصب نشده
    [macos] اعطا نشده
   *[linux] بدون دسترسی
}

platform-driver-phase-downloading = { $os ->
    [windows] در حال دانلود…
    [macos] در حال باز کردن…
   *[linux] در حال آماده‌سازی…
}

platform-driver-phase-running = { $os ->
    [windows] در حال نصب…
    [macos] در حال باز کردن…
   *[linux] در حال گرفتن مجوز…
}

platform-drivers-missing-hint = { $os ->
    [windows] برای اجرای نصب‌کنندهٔ رسمی، کنار هر درایور نصب‌نشده روی «نصب» بزنید
    [macos] تنظیمات سیستم را باز کنید و مجوزهای پایش ورودی و دسترس‌پذیری را به DSMaster بدهید
   *[linux] مجوزها را تنظیم کنید تا DSMaster به دسته دسترسی داشته باشد. رمز عبور فقط یک‌بار درخواست می‌شود.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] وضعیت درایورها به‌روز شد
   *[linux] وضعیت مجوزها به‌روز شد
}

platform-custom-popup-desc = { $os ->
    [windows] اعلان شناور DSMaster را به‌جای اعلان پیش‌فرض ویندوز نشان می‌دهد
    [macos] وضعیت دسته را با امکان پخش صدا اعلام می‌کند
   *[linux] اعلان شناور DSMaster را به‌جای اعلان معمول دسکتاپ نشان می‌دهد
}

platform-driver-install-started = { $os ->
    [windows] در حال دانلود نصب‌کنندهٔ { $name }…
    [macos] در حال باز کردن تنظیمات سیستم…
   *[linux] در حال آماده‌سازی مجوزهای دستگاه…
}

platform-driver-install-running = { $os ->
    [windows] در حال اجرای نصب‌کنندهٔ { $name }…
    [macos] در حال باز کردن حریم خصوصی و امنیت در تنظیمات سیستم…
   *[linux] منتظر رمز عبور شما…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } نصب شد. برای فعال شدن Xbox 360 و DS4، ‏DSMaster را دوباره اجرا کنید.
    [macos] تنظیمات سیستم باز شد. مجوز را بدهید و در صورت درخواست DSMaster را دوباره اجرا کنید.
   *[linux] مجوزها آماده‌اند. برای اعمال آن‌ها دسته را دوباره وصل کنید.
}

platform-driver-installed = { $os ->
    [windows] { $name } نصب شد
    [macos] تنظیمات سیستم باز شد. مجوز را بدهید و در صورت درخواست DSMaster را دوباره اجرا کنید.
   *[linux] مجوزها آماده‌اند. برای اعمال آن‌ها دسته را دوباره وصل کنید.
}

platform-driver-install-incomplete = { $os ->
    [windows] نصب‌کنندهٔ { $name } بسته شد. دوباره بررسی کنید یا در صورت درخواست رایانه را راه‌اندازی مجدد کنید.
    [macos] تنظیمات سیستم باز شد. به DSMaster مجوز پایش ورودی و دسترس‌پذیری بدهید.
   *[linux] تنظیمات انجام شده ولی دسترسی هنوز فعال نیست. دسته را دوباره وصل کنید یا دوباره وارد سیستم شوید و سپس دوباره بررسی کنید.
}

platform-driver-install-failed = { $os ->
    [windows] نصب { $name } ناموفق بود: { $err }
   *[linux] تنظیم مجوزها ناموفق بود: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] در حال دانلود نصب‌کنندهٔ رسمی { $name }…
    [macos] در حال باز کردن تنظیمات سیستم…
   *[linux] در حال آماده‌سازی تنظیم مجوزها…
}

platform-driver-footer-running = { $os ->
    [windows] برای ادامه، نصب { $name } را کامل کنید
    [macos] DSMaster را در تنظیمات سیستم ← حریم خصوصی و امنیت فعال کنید
   *[linux] برای تکمیل تنظیمات، در صورت درخواست رمز عبور را وارد کنید
}

action-select = انتخاب…
notice-tray-unavailable-minimized = ناحیهٔ اعلان‌ها پیدا نشد. پنجره کوچک شد.
notice-reset-to-default = مقدار پیش‌فرض بازگردانده شد
