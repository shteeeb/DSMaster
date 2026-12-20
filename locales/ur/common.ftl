app-name = DSMaster

action-cancel = منسوخ کریں
action-save = محفوظ کریں
action-close = بند کریں
action-apply = لاگو کریں
action-reset = ری سیٹ کریں
action-delete = حذف کریں
action-remove = ہٹائیں
action-add = شامل کریں
action-browse = تلاش کریں
action-open = کھولیں
action-copy = کاپی کریں
action-copied = کاپی ہو گیا
action-done = مکمل
action-confirm = تصدیق کریں
action-enable = فعال کریں
action-disable = غیر فعال کریں
action-refresh = تازہ کریں
action-retry = دوبارہ کوشش کریں
action-dismiss = اطلاع بند کریں
action-dismiss-esc = اطلاع بند کریں (Esc)
action-disconnect = کنکشن منقطع کریں
action-later = بعد میں
action-not-now = ابھی نہیں
action-import = درآمد کریں

state-on = چالو
state-off = بند
state-enabled = فعال
state-disabled = غیر فعال
state-auto = خودکار
state-none = کوئی نہیں
state-default = طے شدہ
state-active = فعال
state-ready = تیار
state-idle = غیر مصروف
state-connected = منسلک
state-disconnected = منقطع
state-unknown = نامعلوم
state-charging = چارج ہو رہا ہے

emu-passthrough = براہِ راست کنکشن
emu-off = بند
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = بلوٹوتھ آڈیو
audio-route-bt-haptics = بلوٹوتھ لمسی بازخورد
audio-route-headset = ہیڈسیٹ
audio-route-usb = USB آڈیو
audio-route-idle = غیر مصروف

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 نہیں ملا۔ ورچوئل DualSense کے لیے vadimgrn/usbip-win2 انسٹال کریں۔
    [macos] macOS پر DualSense ایمولیشن دستیاب نہیں ہے۔ براہِ راست کنکشن استعمال کریں۔
   *[linux] DualShock 4 یا DualSense ایمولیٹ کرنے کے لیے ترتیبات ← سسٹم کی اجازتیں میں ورچوئل DualSense ترتیب دیں۔
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus نہیں ملا۔ Nefarius ViGEmBus انسٹال کریں۔
    [macos] macOS پر ورچوئل کنٹرولر ایمولیشن دستیاب نہیں۔ براہِ راست کنکشن استعمال کریں۔
   *[linux] Xbox 360 کنٹرولر ایمولیٹ کرنے کے لیے ترتیبات ← سسٹم کی اجازتیں میں ورچوئل کنٹرولرز ترتیب دیں۔
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 سے ورچوئل USB DualSense ایمولیٹ کریں
   *[linux] ورچوئل DualSense ایمولیٹ کریں
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 ڈرائیور (vadimgrn/usbip-win2) خود انسٹال کرنا ہوگا
    [macos] macOS پر دستیاب نہیں۔ براہِ راست کنکشن استعمال کریں۔
   *[linux] ترتیبات ← سسٹم کی اجازتیں میں مطلوبہ اجازتیں ترتیب دیں۔
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide ڈرائیور انسٹال نہیں ہے
    [macos] macOS پر اصل کنٹرولر نہیں چھپایا جا سکتا
   *[linux] کنٹرولر چھپانے کے لیے ترتیبات ← سسٹم کی اجازتیں میں اجازتیں ترتیب دیں۔
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide کی خرابی
   *[linux] کنٹرولر چھپایا نہیں جا سکا
}

platform-cloak-tooltip-on = { $os ->
    [windows] اصل DualSense کو HidHide نے چھپا دیا ہے۔ دکھانے کے لیے کلک کریں۔
   *[linux] اصل DualSense گیمز اور ایپس سے چھپا ہے۔ دکھانے کے لیے کلک کریں۔
}

platform-cloak-tooltip-off = { $os ->
    [windows] دوہرے اِن پٹ سے بچنے کے لیے اصل DualSense کو HidHide سے چھپائیں
    [macos] macOS پر اصل DualSense نہیں چھپایا جا سکتا
   *[linux] دوہرے اِن پٹ سے بچنے کے لیے اصل DualSense کو گیمز سے چھپائیں
}

platform-audio-device-card-title = { $os ->
    [windows] Windows آڈیو ڈیوائس (اسپیکر اور مائیک)
    [macos] سسٹم آڈیو ڈیوائس (CoreAudio)
   *[linux] سسٹم آڈیو ڈیوائس (PipeWire یا PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Windows میں ورچوئل آڈیو ڈیوائسز رجسٹر کرنے کے لیے usbip-win2 ڈرائیور ضروری ہے۔
    [macos] macOS پر ورچوئل آڈیو ڈیوائسز بنانے کے لیے CoreAudio HAL پلگ اِن ضروری ہے۔
   *[linux] DualSense آڈیو ڈیوائسز بنانے کے لیے ڈیوائس کی اجازتیں درکار ہیں۔
}

platform-usb-mic-note = { $os ->
    [windows] USB سے منسلک کرنے پر کنٹرولر کا مائیک عام USB مائیک کی طرح کام کرتا ہے۔ Windows کی ساؤنڈ سیٹنگز یا اپنی ایپ میں اِن پٹ کے طور پر «DualSense Wireless Controller» منتخب کریں۔ اوپر والا میٹر بلوٹوتھ مائیک کی سطح دکھاتا ہے۔
    [macos] کنٹرولر کا مائیک USB سے استعمال کرنے کے لیے سسٹم سیٹنگز ← ساؤنڈ یا اپنی ایپ میں اِن پٹ کے طور پر «DualSense Wireless Controller» منتخب کریں۔
   *[linux] کنٹرولر کا مائیک USB سے استعمال کرنے کے لیے ساؤنڈ سیٹنگز یا اپنی ایپ میں اِن پٹ کے طور پر «DualSense Wireless Controller» منتخب کریں۔
}

platform-open-driver-settings = { $os ->
    [windows] ڈرائیور کی ترتیبات کھولیں
   *[linux] اجازتوں کی ترتیبات کھولیں
}

platform-audio-cloak-warning = { $os ->
    [windows] بلوٹوتھ مائیک استعمال کرتے وقت Steam میں غیر مطلوبہ اِن پٹ سے بچنے کے لیے HidHide سے اصل کنٹرولر چھپائیں اور ورچوئل کنٹرولر فعال کریں۔
    [macos] macOS کی ساؤنڈ سیٹنگز میں DualSense کا مائیک براہِ راست استعمال کرنے کے لیے USB سے منسلک کریں۔
   *[linux] بلوٹوتھ مائیک استعمال کرتے وقت گیمز میں دوہرے اِن پٹ سے بچنے کے لیے اصل کنٹرولر چھپا کر ورچوئل کنٹرولر فعال کریں۔ Steam Input اب بھی اصل کنٹرولر کو دیکھ سکتا ہے۔
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows کی ساؤنڈ سیٹنگز میں اسپیکر آؤٹ پٹ رجسٹر کرتا ہے
    [macos] ورچوئل اسپیکر آؤٹ پٹ۔ macOS پر CoreAudio HAL پلگ اِن درکار ہے۔
   *[linux] PipeWire یا PulseAudio میں DualSense اسپیکر آؤٹ پٹ بناتا ہے
}

platform-audio-mic-desc = { $os ->
    [windows] Windows کی ساؤنڈ سیٹنگز میں مائیکروفون اِن پٹ رجسٹر کرتا ہے
    [macos] ورچوئل مائیکروفون اِن پٹ۔ macOS پر CoreAudio HAL پلگ اِن درکار ہے۔
   *[linux] PipeWire یا PulseAudio میں DualSense مائیکروفون اِن پٹ بناتا ہے
}

platform-sys-mic-badge = { $os ->
    [windows] Windows مائیک
    [macos] Mac مائیک
   *[linux] سسٹم مائیک
}

platform-sys-mic-toggle-title = { $os ->
    [windows] مائیک بٹن Windows مائیک کو کنٹرول کرتا ہے
   *[linux] مائیک بٹن سسٹم مائیک کو کنٹرول کرتا ہے
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows کے طے شدہ مائیک کو خاموش یا بحال کرتا ہے اور نارنجی ایل ای ڈی کو ہم آہنگ کرتا ہے۔ خاموش کرنے والے بٹن کی حسبِ ضرورت میپنگ بند ہو جاتی ہے۔
    [macos] طے شدہ CoreAudio مائیک کو خاموش یا بحال کرتا ہے اور نارنجی ایل ای ڈی کو ہم آہنگ کرتا ہے۔ خاموش کرنے والے بٹن کی حسبِ ضرورت میپنگ بند ہو جاتی ہے۔
   *[linux] طے شدہ PipeWire یا PulseAudio مائیک کو خاموش یا بحال کرتا ہے اور نارنجی ایل ای ڈی کو ہم آہنگ کرتا ہے۔ خاموش کرنے والے بٹن کی حسبِ ضرورت میپنگ بند ہو جاتی ہے۔
}

platform-sys-mic-locked-info = { $os ->
    [windows] مائیک خاموش کرنے والا بٹن Windows کے مائیک کو کنٹرول کر رہا ہے۔ اس کی میپنگ یا شارٹ کٹ تبدیل کرنے کے لیے اوپر والا اختیار بند کریں۔
   *[linux] مائیک خاموش کرنے والا بٹن سسٹم کے مائیک کو کنٹرول کر رہا ہے۔ اس کی میپنگ یا شارٹ کٹ تبدیل کرنے کے لیے اوپر والا اختیار بند کریں۔
}

platform-hotkey-record-prompt = { $os ->
    [windows] کوئی بھی کلید دبائیں… (منسوخ کرنے کے لیے Esc)
   *[linux] اس ونڈو میں کوئی بھی کلید دبائیں… (منسوخ کرنے کے لیے Esc)
}

platform-macro-step-record-prompt = { $os ->
    [windows] اس مرحلے کی کلید دبائیں… (منسوخ کرنے کے لیے Esc)
   *[linux] اس ونڈو میں اس مرحلے کی کلید دبائیں… (منسوخ کرنے کے لیے Esc)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] کنٹرولر منسلک ہو تو بیٹری کی سطح الگ ٹرے آئیکن میں دکھائیں۔ کنکشن منقطع ہونے پر خودکار طور پر چھپانے کے لیے اسے ایک بار پن کریں۔
    [macos] کنٹرولر منسلک ہو تو بیٹری کی سطح مینو بار کے الگ آئیکن میں دکھائیں۔
   *[linux] کنٹرولر منسلک ہو تو بیٹری کی سطح الگ ٹرے آئیکن میں دکھائیں۔
}

platform-run-at-startup-title = { $os ->
    [windows] Windows کے ساتھ شروع کریں
   *[linux] لاگ اِن پر شروع کریں
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows میں سائن اِن کرتے وقت DSMaster خودکار طور پر شروع کریں
    [macos] macOS میں لاگ اِن کرتے وقت DSMaster خودکار طور پر شروع کریں
   *[linux] لاگ اِن کرتے وقت DSMaster خودکار طور پر شروع کریں
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] اسٹارٹ اپ رجسٹری کی خرابی
    [macos] لاگ اِن آئٹم کی خرابی
   *[linux] خودکار آغاز کی خرابی
}

platform-drivers-card-title = { $os ->
    [windows] سسٹم ڈرائیورز
   *[linux] سسٹم کی اجازتیں
}

platform-settings-subtitle = { $os ->
    [windows] اسٹارٹ اپ، اطلاعات، انضمام، سسٹم ڈرائیورز اور مقامی کنفیگریشن
   *[linux] اسٹارٹ اپ، اطلاعات، انضمام، سسٹم کی اجازتیں اور مقامی کنفیگریشن
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] رسائی پذیری
   *[linux] ورچوئل کنٹرولرز
}

platform-vigem-row-desc = { $os ->
    [windows] ورچوئل Xbox 360 اور DualShock 4 کنٹرولرز کی نقل بناتا ہے
    [macos] کنٹرولر سے ماؤس، کی بورڈ اور میڈیا کیز کے احکامات بھیجنے کے لیے درکار ہے
   *[linux] Xbox 360 کنٹرولر، ماؤس اور کی بورڈ کی نقل بنانے کی سہولت دیتا ہے
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] اِن پٹ مانیٹرنگ
   *[linux] کنٹرولر تک رسائی
}

platform-hidhide-row-desc = { $os ->
    [windows] دوہرے اِن پٹ سے بچنے کے لیے اصل DualSense کو چھپاتا ہے
    [macos] USB اور بلوٹوتھ کے ذریعے DualSense کا اِن پٹ پڑھنے کے لیے درکار ہے
   *[linux] DSMaster کو DualSense کا اِن پٹ پڑھنے اور اسے گیمز سے چھپانے کی اجازت دیتا ہے تاکہ دوہرا اِن پٹ نہ آئے
}

platform-hidhide-row-desc-arm64 = دوہرے اِن پٹ سے بچنے کے لیے اصل DualSense کو چھپاتا ہے · ARM64 پر دستی انسٹالیشن (رہنما کھولتا ہے)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] ورچوئل کنٹرولرز اور چھپانے کی سہولت
   *[linux] ورچوئل DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense ایمولیشن کے لیے ورچوئل USB ہوسٹ۔ سخت اینٹی چیٹ والے گیمز میں براہِ راست کنکشن استعمال کریں۔
    [macos] macOS پر Xbox 360، DS4 یا DualSense ایمولیشن اور کنٹرولر چھپانے کی سہولت دستیاب نہیں۔ براہِ راست کنکشن استعمال کریں۔
   *[linux] DualShock 4 یا DualSense ایمولیشن ممکن بناتا ہے۔ سخت اینٹی چیٹ والے گیمز میں براہِ راست کنکشن استعمال کریں۔
}

platform-driver-install-button = { $os ->
    [windows] انسٹال کریں
    [macos] سسٹم سیٹنگز کھولیں
   *[linux] اجازتیں ترتیب دیں
}

platform-driver-status-ok = { $os ->
    [windows] انسٹال ہو گیا
    [macos] اجازت مل گئی
   *[linux] تیار
}

platform-driver-status-missing = { $os ->
    [windows] انسٹال نہیں
    [macos] اجازت نہیں ملی
   *[linux] رسائی نہیں
}

platform-driver-phase-downloading = { $os ->
    [windows] ڈاؤن لوڈ ہو رہا ہے…
    [macos] کھل رہا ہے…
   *[linux] تیاری ہو رہی ہے…
}

platform-driver-phase-running = { $os ->
    [windows] انسٹال ہو رہا ہے…
    [macos] کھل رہا ہے…
   *[linux] اجازت لی جا رہی ہے…
}

platform-drivers-missing-hint = { $os ->
    [windows] غیر نصب شدہ ڈرائیور کا آفیشل انسٹالر چلانے کے لیے «انسٹال کریں» پر کلک کریں
    [macos] سسٹم سیٹنگز کھولیں اور DSMaster کو اِن پٹ مانیٹرنگ اور رسائی پذیری کی اجازت دیں
   *[linux] DSMaster کو کنٹرولر تک رسائی دینے کے لیے اجازتیں ترتیب دیں۔ پاس ورڈ ایک بار مانگا جائے گا۔
}

platform-drivers-refreshed-notice = { $os ->
    [windows] ڈرائیورز کی حالت تازہ کر دی گئی
   *[linux] اجازتوں کی حالت تازہ کر دی گئی
}

platform-custom-popup-desc = { $os ->
    [windows] Windows کی طے شدہ اطلاعات کی جگہ DSMaster کا اوورلے دکھائیں
    [macos] کنٹرولر کی حالت کی اطلاعات دکھائیں۔ آواز اختیاری ہے۔
   *[linux] ڈیسک ٹاپ کی طے شدہ اطلاعات کی جگہ DSMaster کا اوورلے دکھائیں
}

platform-driver-install-started = { $os ->
    [windows] { $name } کا انسٹالر ڈاؤن لوڈ ہو رہا ہے…
    [macos] سسٹم سیٹنگز کھل رہی ہیں…
   *[linux] ڈیوائس کی اجازتوں کی تیاری ہو رہی ہے…
}

platform-driver-install-running = { $os ->
    [windows] { $name } کا انسٹالر چل رہا ہے…
    [macos] سسٹم سیٹنگز میں رازداری اور تحفظ کھل رہے ہیں…
   *[linux] پاس ورڈ کا انتظار ہے…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } انسٹال ہو گیا۔ Xbox 360 اور DS4 فعال کرنے کے لیے DSMaster دوبارہ شروع کریں۔
    [macos] سسٹم سیٹنگز کھل گئی ہیں۔ اجازت دیں اور کہے جانے پر DSMaster دوبارہ شروع کریں۔
   *[linux] اجازتیں تیار ہیں۔ لاگو کرنے کے لیے کنٹرولر دوبارہ منسلک کریں۔
}

platform-driver-installed = { $os ->
    [windows] { $name } انسٹال ہو گیا
    [macos] سسٹم سیٹنگز کھل گئی ہیں۔ اجازت دیں اور کہے جانے پر DSMaster دوبارہ شروع کریں۔
   *[linux] اجازتیں تیار ہیں۔ لاگو کرنے کے لیے کنٹرولر دوبارہ منسلک کریں۔
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } کا انسٹالر بند ہو گیا۔ دوبارہ جانچیں یا کہے جانے پر کمپیوٹر دوبارہ شروع کریں۔
    [macos] سسٹم سیٹنگز کھل گئی ہیں۔ DSMaster کو اِن پٹ مانیٹرنگ اور رسائی پذیری کی اجازت دیں۔
   *[linux] سیٹ اپ مکمل ہے، مگر رسائی ابھی فعال نہیں۔ کنٹرولر دوبارہ منسلک کریں یا دوبارہ لاگ اِن کریں، پھر دوبارہ جانچیں۔
}

platform-driver-install-failed = { $os ->
    [windows] { $name } کی انسٹالیشن ناکام: { $err }
   *[linux] اجازتیں ترتیب دینے میں ناکامی: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name } کا آفیشل انسٹالر ڈاؤن لوڈ ہو رہا ہے…
    [macos] سسٹم سیٹنگز کھل رہی ہیں…
   *[linux] اجازتیں ترتیب دینے کی تیاری ہو رہی ہے…
}

platform-driver-footer-running = { $os ->
    [windows] آگے بڑھنے کے لیے { $name } کی انسٹالیشن مکمل کریں
    [macos] سسٹم سیٹنگز ← رازداری اور تحفظ میں DSMaster کو اجازت دیں
   *[linux] سیٹ اپ مکمل کرنے کے لیے کہے جانے پر پاس ورڈ درج کریں
}

action-select = منتخب کریں…
notice-tray-unavailable-minimized = سسٹم ٹرے نہیں ملی۔ ونڈو کو چھوٹا کر دیا گیا۔
notice-reset-to-default = طے شدہ قدر بحال ہو گئی
