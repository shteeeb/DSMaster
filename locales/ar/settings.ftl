settings-title = الإعدادات

settings-tab-general = عام
settings-tab-drivers = { $os ->
    [windows] برامج التشغيل
   *[linux] الأذونات
}
settings-tab-integrations = عمليات التكامل
settings-tab-updates = التحديثات والبيانات

settings-language-title = اللغة
settings-language-desc = اختر لغة عرض DSMaster
settings-language-system = لغة النظام

enum-theme-dark = داكن
enum-theme-light = فاتح
enum-theme-system = حسب النظام

enum-appear-auto-white = تلقائي (أبيض)
enum-appear-auto-black = تلقائي (أسود)
enum-appear-ds-white = DS أبيض
enum-appear-ds-black = DS أسود
enum-appear-edge-white = Edge أبيض
enum-appear-edge-black = Edge أسود

settings-appearance-title = المظهر
settings-appearance-subtitle = لوحة الألوان ولون التمييز وسمة النظام وصورة وحدة التحكم في الإشعارات
settings-appearance-mode = وضع المظهر
settings-appearance-mode-desc = اختر المظهر الداكن أو الفاتح أو اتبع إعداد النظام
settings-palette-title = لوحة الألوان
settings-palette-desc = تعرض كل بطاقة معاينة لـ DSMaster بلوحة الألوان المقابلة.
settings-accent-title = لون التمييز
settings-accent-default-tip = استخدام لون تمييز { $palette } ‏({ $accent })
settings-accent-lightbar = شريط الإضاءة
settings-accent-lightbar-tip = اشتقاق لون تمييز من لون شريط الإضاءة في ملف التعريف النشط مع ضبط التباين
settings-accent-desc-lightbar-active = استخدام لون شريط الإضاءة في ملف التعريف النشط بعد ضبط التباين
settings-accent-desc-lightbar-fallback = يُستخدم لون اللوحة الافتراضي. فعّل لونًا ثابتًا أو تفاعليًا لشريط الإضاءة من قسم الإضاءة.
settings-accent-desc-default = يُستخدم لون التمييز الخاص بلوحة الألوان النشطة
settings-accent-desc-custom = يُطبق على المفاتيح وأشرطة التمرير والتبويبات النشطة وحدود التركيز
settings-popup-art-title = صورة وحدة التحكم في الإشعارات
settings-popup-art-desc = يتعرّف تلقائيًا على DualSense أو Edge. يمكنك اختيار الأبيض أو الأسود أو تحديد الطراز يدويًا.
settings-reduce-motion-title = تقليل الحركة
settings-reduce-motion-desc = يعطّل حركة عناصر التحكم وظهور البطاقات بالتتابع والانتقالات البسيطة في الواجهة

settings-startup-title = بدء التشغيل ومنطقة الإشعارات
settings-no-tray-title = لم يُعثر على منطقة إشعارات النظام
settings-no-tray-body = سيؤدي إغلاق النافذة إلى إنهاء DSMaster.
settings-work-bg-title = التشغيل في الخلفية
settings-work-bg-desc = متابعة التشغيل في منطقة الإشعارات عند إغلاق النافذة
settings-start-min-title = بدء التشغيل في وضع مصغّر
settings-start-min-desc = التشغيل في منطقة الإشعارات عند البدء دون فتح النافذة
settings-sep-batt-title = أيقونة منفصلة للبطارية
settings-hide-to-tray = إخفاء في منطقة الإشعارات

settings-drivers-recheck = تحقّق مجددًا
settings-drivers-finishing = جارٍ الإنهاء…
settings-drivers-refreshing = جارٍ تحديث حالة { $name }…
settings-drivers-installing-title = { $os ->
    [windows] جارٍ تثبيت برنامج التشغيل
   *[linux] جارٍ إعداد الأذونات
}
settings-drivers-action-rec = يوصى باتخاذ إجراء
settings-drivers-not-supported = غير مدعوم
settings-active-hw-title = الأجهزة النشطة
settings-active-hw-desc = وحدات التحكم المكتشفة حاليًا عبر USB أو Bluetooth
settings-active-hw-none = لم يُعثر على وحدات
settings-active-hw-multi = عدد الوحدات المتصلة: { $count } · { $model } ‏({ $transport })

settings-notif-title = الإشعارات
settings-notif-test = اختبار الإشعار المنبثق
settings-notif-desktop-title = إشعارات سطح المكتب
settings-notif-desktop-desc = يعرض إشعارات عند اتصال وحدات التحكم أو انفصالها أو انخفاض شحنها
settings-notif-custom-title = إشعارات منبثقة مخصصة
settings-notif-sound-title = صوت إشعار مخصص
settings-notif-sound-desc = يشغّل النغمة المخصصة عند ظهور إشعار وحدة التحكم
settings-notif-vol-label = مستوى صوت نغمة الإشعار
settings-notif-size-title = حجم الإشعار المخصص
settings-notif-size-desc = مقياس العرض الحالي: { $scale }٪
settings-notif-conn-title = تنبيهات الاتصال وقطع الاتصال
settings-notif-conn-desc = إرسال إشعار عند اتصال DualSense أو انفصالها
settings-notif-low-title = تنبيهات انخفاض شحن البطارية
settings-notif-low-desc = إرسال تنبيه عند بلوغ الحد المحدد لشحن البطارية

settings-integrations-title = عمليات التكامل (CemuHook وتعديلات DSX)
settings-dsu-title = خادم CemuHook / DSU
settings-dsu-desc = إرسال بيانات الجيروسكوب ومقياس التسارع بعد معايرتها وبيانات لوحة اللمس إلى المحاكيات (Cemu وDolphin وRyujinx وRPCS3)
settings-dsu-listening = { $clients ->
    [one] الاستماع على ‎127.0.0.1:{ $port }‎ · عميل واحد
   *[other] الاستماع على ‎127.0.0.1:{ $port }‎ · عدد العملاء: { $clients }
}
settings-starting-on-port = بدء التشغيل على المنفذ { $port }
settings-dsx-title = خادم UDP لتعديلات DSX
settings-dsx-desc = يستمع على منفذ DSX ‏UDP ‏(6969) للسماح لتعديلات الألعاب بالتحكم في الزناد التكيفي ومؤشرات LED
settings-dsx-state-active = التحكم بواسطة تعديل نشط
settings-dsx-state-waiting = في انتظار التعديلات
settings-dsx-listening = الاستماع على ‎127.0.0.1:{ $port }‎ · { $state } (عدد الحزم: { $packets })
settings-dsx-reset-btn = إلغاء تحكم التعديل
settings-dsx-reset-notice = تم إلغاء تحكم تعديل DSX

settings-updates-title = التحديثات
settings-updates-checking = جارٍ التحقق…
settings-updates-updating = جارٍ التحديث…
settings-updates-check-now = تحقق الآن
settings-updates-ready = DSMaster v{ $version } جاهز
settings-updates-verified = تم التحقق باستخدام المجاميع الاختبارية SHA-256 من GitHub Releases.
settings-updates-auto-title = التحقّق من التحديثات عند بدء التشغيل
settings-updates-auto-desc = يتحقّق في الخلفية من إصدار DSMaster جديد على GitHub Releases
settings-updates-installed-title = الإصدار المثبّت
settings-updates-installed-desc = المصدر: GitHub Releases ‏(tassak-dozu/DSMaster)

settings-config-title = التهيئة والبيانات
settings-config-subtitle = تُحفظ ملفات التعريف وإعدادات التطبيق محليًا بصيغة TOML
settings-config-open-folder = فتح مجلد التهيئة
settings-config-open-failed = تعذّر فتح المجلد: { $err }
settings-config-reload = إعادة التحميل من القرص
settings-config-reloaded = أُعيد تحميل التهيئة
settings-config-reset = إعادة ضبط كل الإعدادات
settings-config-reset-done = استُعيدت الإعدادات الافتراضية

updater-available-notice = تحديث متاح: v{ $version }
updater-up-to-date = محدّث
updater-up-to-date-notice = DSMaster v{ $version } محدّث
updater-downloading = جارٍ تنزيل DSMaster v{ $version }…
updater-verifying = جارٍ التحقّق من المجموع الاختباري SHA-256 للإصدار v{ $version }…
updater-extracting = جارٍ فك ضغط DSMaster v{ $version }…
updater-failed = فشل التحديث: { $err }
updater-phase-downloading = جارٍ التنزيل…
updater-phase-verifying = جارٍ التحقّق…
updater-phase-extracting = جارٍ فك الضغط…
updater-phase-restarting = جارٍ إعادة التشغيل…
updater-phase-failed = فشل

updater-checking-releases = جارٍ التحقّق من GitHub Releases…
