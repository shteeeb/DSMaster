app-name = DSMaster

action-cancel = إلغاء
action-save = حفظ
action-close = إغلاق
action-apply = تطبيق
action-reset = إعادة ضبط
action-delete = حذف
action-remove = إزالة
action-add = إضافة
action-browse = استعراض
action-open = فتح
action-copy = نسخ
action-copied = تم النسخ
action-done = تم
action-confirm = تأكيد
action-enable = تمكين
action-disable = تعطيل
action-refresh = تحديث
action-retry = إعادة المحاولة
action-dismiss = تجاهل
action-dismiss-esc = تجاهل (Esc)
action-disconnect = قطع الاتصال
action-later = لاحقًا
action-not-now = ليس الآن
action-import = استيراد

state-on = تشغيل
state-off = إيقاف
state-enabled = ممكّن
state-disabled = معطّل
state-auto = تلقائي
state-none = لا شيء
state-default = افتراضي
state-active = نشط
state-ready = جاهز
state-idle = خامل
state-connected = متصل
state-disconnected = غير متصل
state-unknown = غير معروف
state-charging = جارٍ الشحن

emu-passthrough = اتصال مباشر
emu-off = إيقاف
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = صوت Bluetooth
audio-route-bt-haptics = استجابة لمسية عبر Bluetooth
audio-route-headset = سماعة رأس
audio-route-usb = صوت USB
audio-route-idle = خامل

platform-vds-missing-notice = { $os ->
    [windows] لم يُعثر على usbip-win2. ثبّت vadimgrn/usbip-win2 لاستخدام DualSense افتراضي.
    [macos] محاكاة DualSense غير متاحة على macOS. استخدم الاتصال المباشر.
   *[linux] لمحاكاة DualShock 4 أو DualSense، اضبط DualSense افتراضي في الإعدادات ← أذونات النظام.
}

platform-vigem-missing-notice = { $os ->
    [windows] لم يُعثر على ViGEmBus. ثبّت Nefarius ViGEmBus.
    [macos] محاكاة وحدات التحكم غير متاحة على macOS. استخدم الاتصال المباشر.
   *[linux] لمحاكاة وحدة Xbox 360، اضبط وحدات تحكم افتراضية في الإعدادات ← أذونات النظام.
}

platform-vds-tooltip-ready = { $os ->
    [windows] محاكاة DualSense افتراضي عبر USB باستخدام usbip-win2
   *[linux] محاكاة DualSense افتراضي
}

platform-vds-tooltip-missing = { $os ->
    [windows] يتطلب تثبيت برنامج التشغيل usbip-win2 ‏(vadimgrn/usbip-win2)
    [macos] غير متاح على macOS. استخدم الاتصال المباشر.
   *[linux] يلزم ضبط الأذونات في الإعدادات ← أذونات النظام.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] برنامج تشغيل HidHide غير مثبّت
    [macos] إخفاء وحدة التحكم الفعلية غير متاح على macOS
   *[linux] لإخفاء وحدة التحكم، اضبط الأذونات في الإعدادات ← أذونات النظام.
}

platform-cloak-error-prefix = { $os ->
    [windows] خطأ في HidHide
   *[linux] تعذّر إخفاء وحدة التحكم
}

platform-cloak-tooltip-on = { $os ->
    [windows] أخفى HidHide وحدة DualSense الفعلية. انقر لإظهارها.
   *[linux] وحدة DualSense الفعلية مخفية عن الألعاب والتطبيقات. انقر لإظهارها.
}

platform-cloak-tooltip-off = { $os ->
    [windows] أخفِ وحدة DualSense الفعلية عبر HidHide لمنع الإدخال المزدوج
    [macos] إخفاء وحدة DualSense الفعلية غير متاح على macOS
   *[linux] أخفِ وحدة DualSense الفعلية عن الألعاب لمنع الإدخال المزدوج
}

platform-audio-device-card-title = { $os ->
    [windows] جهاز صوت Windows (مكبر الصوت والميكروفون)
    [macos] جهاز صوت النظام (CoreAudio)
   *[linux] جهاز صوت النظام (PipeWire أو PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] يلزم برنامج تشغيل usbip-win2 لتسجيل أجهزة صوت افتراضية في Windows.
    [macos] يلزم ملحق HAL لـ CoreAudio لإنشاء أجهزة صوت افتراضية على macOS.
   *[linux] يلزم إذن الوصول إلى الجهاز لإنشاء أجهزة صوت DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] عند الاتصال عبر USB يعمل ميكروفون وحدة التحكم كميكروفون USB عادي. اختر «DualSense Wireless Controller» من إعدادات الصوت في Windows أو في تطبيقك. يعرض المؤشر أعلاه مستوى ميكروفون Bluetooth.
    [macos] لاستخدام ميكروفون وحدة التحكم عبر USB، اختر «DualSense Wireless Controller» للإدخال من إعدادات النظام ← الصوت أو من تطبيقك.
   *[linux] لاستخدام ميكروفون وحدة التحكم عبر USB، اختر «DualSense Wireless Controller» للإدخال من إعدادات الصوت أو من تطبيقك.
}

platform-open-driver-settings = { $os ->
    [windows] فتح إعدادات برامج التشغيل
   *[linux] فتح إعدادات الأذونات
}

platform-audio-cloak-warning = { $os ->
    [windows] أخفِ الوحدة الفعلية باستخدام HidHide وفعّل وحدة افتراضية لاستخدام ميكروفون Bluetooth دون إدخالات غير مقصودة في Steam.
    [macos] صِل الوحدة عبر USB لاستخدام ميكروفون DualSense مباشرةً من إعدادات الصوت في macOS.
   *[linux] أخفِ وحدة التحكم الفعلية وفعّل وحدة افتراضية لاستخدام ميكروفون Bluetooth دون إدخال مزدوج في الألعاب. قد يستمر Steam Input في رؤية الوحدة الفعلية.
}

platform-audio-speaker-desc = { $os ->
    [windows] يسجّل مخرج مكبر صوت في إعدادات صوت Windows
    [macos] مخرج مكبر صوت افتراضي. يلزم ملحق HAL لـ CoreAudio على macOS.
   *[linux] ينشئ مخرج مكبر صوت DualSense في PipeWire أو PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] يسجّل مدخل ميكروفون في إعدادات صوت Windows
    [macos] مدخل ميكروفون افتراضي. يلزم ملحق HAL لـ CoreAudio على macOS.
   *[linux] ينشئ مدخل ميكروفون DualSense في PipeWire أو PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] ميكروفون Windows
    [macos] ميكروفون Mac
   *[linux] ميكروفون النظام
}

platform-sys-mic-toggle-title = { $os ->
    [windows] زر الميكروفون يتحكم في ميكروفون Windows
   *[linux] زر الميكروفون يتحكم في ميكروفون النظام
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] يبدّل كتم ميكروفون Windows الافتراضي ويزامن المؤشر البرتقالي. يعطّل التعيين المخصص لزر الكتم.
    [macos] يبدّل كتم ميكروفون CoreAudio الافتراضي ويزامن المؤشر البرتقالي. يعطّل التعيين المخصص لزر الكتم.
   *[linux] يبدّل كتم ميكروفون PipeWire أو PulseAudio الافتراضي ويزامن المؤشر البرتقالي. يعطّل التعيين المخصص لزر الكتم.
}

platform-sys-mic-locked-info = { $os ->
    [windows] زر الكتم يتحكم في ميكروفون Windows. أوقف الخيار أعلاه لتغيير تعيينه أو اختصاره.
   *[linux] زر الكتم يتحكم في ميكروفون النظام. أوقف الخيار أعلاه لتغيير تعيينه أو اختصاره.
}

platform-hotkey-record-prompt = { $os ->
    [windows] اضغط أي مفتاح… (Esc للإلغاء)
   *[linux] اضغط أي مفتاح في هذه النافذة… (Esc للإلغاء)
}

platform-macro-step-record-prompt = { $os ->
    [windows] اضغط مفتاح هذه الخطوة… (Esc للإلغاء)
   *[linux] اضغط مفتاح هذه الخطوة في هذه النافذة… (Esc للإلغاء)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] يعرض شحن البطارية في أيقونة منفصلة عند اتصال وحدة التحكم. ثبّت الأيقونة مرة واحدة لإخفائها تلقائيًا عند قطع الاتصال.
    [macos] يعرض شحن البطارية في أيقونة منفصلة بشريط القوائم عند اتصال وحدة التحكم.
   *[linux] يعرض شحن البطارية في أيقونة منفصلة بمنطقة الإشعارات عند اتصال وحدة التحكم.
}

platform-run-at-startup-title = { $os ->
    [windows] التشغيل عند بدء تشغيل Windows
   *[linux] التشغيل عند تسجيل الدخول
}

platform-run-at-startup-desc = { $os ->
    [windows] تشغيل DSMaster تلقائيًا عند تسجيل الدخول إلى Windows
    [macos] تشغيل DSMaster تلقائيًا عند تسجيل الدخول إلى macOS
   *[linux] تشغيل DSMaster تلقائيًا عند تسجيل الدخول
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] خطأ في سجل بدء التشغيل
    [macos] خطأ في عنصر تسجيل الدخول
   *[linux] خطأ في التشغيل التلقائي
}

platform-drivers-card-title = { $os ->
    [windows] برامج تشغيل النظام
   *[linux] أذونات النظام
}

platform-settings-subtitle = { $os ->
    [windows] بدء التشغيل والإشعارات وعمليات التكامل وبرامج تشغيل النظام والتهيئة المحلية
   *[linux] بدء التشغيل والإشعارات وعمليات التكامل وأذونات النظام والتهيئة المحلية
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] تسهيلات الاستخدام
   *[linux] وحدات تحكم افتراضية
}

platform-vigem-row-desc = { $os ->
    [windows] يحاكي وحدات تحكم Xbox 360 وDualShock 4 الافتراضية
    [macos] مطلوب لإرسال أوامر الفأرة ولوحة المفاتيح ومفاتيح الوسائط من وحدة التحكم
   *[linux] يتيح محاكاة وحدة تحكم Xbox 360 وفأرة ولوحة مفاتيح
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] مراقبة الإدخال
   *[linux] الوصول إلى وحدة التحكم
}

platform-hidhide-row-desc = { $os ->
    [windows] يخفي وحدة DualSense الفعلية لمنع الإدخال المزدوج
    [macos] مطلوب لقراءة بيانات إدخال DualSense عبر USB وBluetooth
   *[linux] يتيح لـ DSMaster قراءة بيانات DualSense وإخفاء الوحدة عن الألعاب لمنع الإدخال المزدوج
}

platform-hidhide-row-desc-arm64 = يخفي DualSense الفعلي لمنع الإدخال المزدوج · تثبيت يدوي على ARM64 (يفتح الدليل)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] وحدات التحكم الافتراضية والإخفاء
   *[linux] DualSense افتراضي
}

platform-vds-row-desc = { $os ->
    [windows] مضيف USB افتراضي لمحاكاة DualSense. استخدم الاتصال المباشر مع أنظمة مكافحة الغش الصارمة.
    [macos] لا يدعم macOS محاكاة Xbox 360 أو DS4 أو DualSense أو إخفاء الوحدة. استخدم الاتصال المباشر.
   *[linux] يتيح محاكاة DualShock 4 أو DualSense. استخدم الاتصال المباشر مع أنظمة مكافحة الغش الصارمة.
}

platform-driver-install-button = { $os ->
    [windows] تثبيت
    [macos] فتح إعدادات النظام
   *[linux] إعداد الأذونات
}

platform-driver-status-ok = { $os ->
    [windows] مثبّت
    [macos] مسموح
   *[linux] جاهز
}

platform-driver-status-missing = { $os ->
    [windows] غير مثبّت
    [macos] غير مسموح
   *[linux] لا يوجد وصول
}

platform-driver-phase-downloading = { $os ->
    [windows] جارٍ التنزيل…
    [macos] جارٍ الفتح…
   *[linux] جارٍ التحضير…
}

platform-driver-phase-running = { $os ->
    [windows] جارٍ التثبيت…
    [macos] جارٍ الفتح…
   *[linux] جارٍ منح الإذن…
}

platform-drivers-missing-hint = { $os ->
    [windows] انقر فوق «تثبيت» بجانب برنامج التشغيل المفقود لتشغيل المثبِّت الرسمي
    [macos] افتح إعدادات النظام وامنح DSMaster إذني مراقبة الإدخال وتسهيلات الاستخدام
   *[linux] اضبط الأذونات للسماح لـ DSMaster بالوصول إلى وحدة التحكم. سيُطلب منك إدخال كلمة المرور مرة واحدة.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] تم تحديث حالة برامج التشغيل
   *[linux] تم تحديث حالة الأذونات
}

platform-custom-popup-desc = { $os ->
    [windows] يعرض إشعارات وحدة التحكم العائمة من DSMaster بدل إشعارات Windows الافتراضية
    [macos] يعرض إشعارات بحالة وحدة التحكم مع صوت اختياري
   *[linux] يعرض إشعارات وحدة التحكم العائمة من DSMaster بدل إشعارات سطح المكتب العادية
}

platform-driver-install-started = { $os ->
    [windows] جارٍ تنزيل مثبّت { $name }…
    [macos] جارٍ فتح إعدادات النظام…
   *[linux] جارٍ تحضير إعداد أذونات الجهاز…
}

platform-driver-install-running = { $os ->
    [windows] جارٍ تشغيل مثبّت { $name }…
    [macos] جارٍ فتح الخصوصية والأمان في إعدادات النظام…
   *[linux] في انتظار كلمة المرور…
}

platform-driver-installed-restart = { $os ->
    [windows] تم تثبيت { $name }. أعد تشغيل DSMaster لتمكين Xbox 360 وDS4.
    [macos] فُتحت إعدادات النظام. امنح الإذن وأعد تشغيل DSMaster إذا طُلب منك ذلك.
   *[linux] الأذونات جاهزة. أعد توصيل وحدة التحكم لتطبيقها.
}

platform-driver-installed = { $os ->
    [windows] تم تثبيت { $name }
    [macos] فُتحت إعدادات النظام. امنح الإذن وأعد تشغيل DSMaster إذا طُلب منك ذلك.
   *[linux] الأذونات جاهزة. أعد توصيل وحدة التحكم لتطبيقها.
}

platform-driver-install-incomplete = { $os ->
    [windows] أُغلق مثبّت { $name }. تحقّق مجددًا أو أعد تشغيل الحاسوب إذا طُلب منك ذلك.
    [macos] فُتحت إعدادات النظام. امنح DSMaster إذني مراقبة الإدخال وتسهيلات الاستخدام.
   *[linux] اكتمل الإعداد ولكن الوصول غير مفعّل بعد. أعد توصيل وحدة التحكم أو سجّل الخروج ثم ادخل مجددًا، وبعد ذلك تحقّق مجددًا.
}

platform-driver-install-failed = { $os ->
    [windows] فشل تثبيت { $name }: { $err }
   *[linux] فشل إعداد الأذونات: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] جارٍ تنزيل المثبّت الرسمي لـ { $name }…
    [macos] جارٍ فتح إعدادات النظام…
   *[linux] جارٍ تحضير إعداد الأذونات…
}

platform-driver-footer-running = { $os ->
    [windows] أكمل تثبيت { $name } للمتابعة
    [macos] فعّل DSMaster في إعدادات النظام ← الخصوصية والأمان
   *[linux] أدخل كلمة المرور عند الطلب لإكمال الإعداد
}

action-select = اختيار…
notice-tray-unavailable-minimized = لم يُعثر على منطقة إشعارات. صُغّرت النافذة.
notice-reset-to-default = تمت استعادة القيمة الافتراضية
