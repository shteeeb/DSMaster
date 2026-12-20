app-name = DSMaster

action-cancel = ביטול
action-save = שמירה
action-close = סגירה
action-apply = החלה
action-reset = איפוס
action-delete = מחיקה
action-remove = הסרה
action-add = הוספה
action-browse = עיון
action-open = פתיחה
action-copy = העתקה
action-copied = הועתק
action-done = סיום
action-confirm = אישור
action-enable = הפעלה
action-disable = השבתה
action-refresh = רענון
action-retry = ניסיון חוזר
action-dismiss = סגירת הודעה
action-dismiss-esc = סגירת הודעה (Esc)
action-disconnect = ניתוק
action-later = מאוחר יותר
action-not-now = לא עכשיו
action-import = ייבוא

state-on = מופעל
state-off = כבוי
state-enabled = מופעל
state-disabled = מושבת
state-auto = אוטומטי
state-none = ללא
state-default = ברירת מחדל
state-active = פעיל
state-ready = מוכן
state-idle = בהמתנה
state-connected = מחובר
state-disconnected = מנותק
state-unknown = לא ידוע
state-charging = בטעינה

emu-passthrough = חיבור ישיר
emu-off = כבוי
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = שמע Bluetooth
audio-route-bt-haptics = משוב מישושי ב־Bluetooth
audio-route-headset = אוזניות עם מיקרופון
audio-route-usb = שמע USB
audio-route-idle = בהמתנה

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 לא זוהה. התקינו את vadimgrn/usbip-win2 לשימוש ב־DualSense וירטואלי.
    [macos] הדמיית DualSense אינה זמינה ב־macOS. השתמשו בחיבור ישיר.
   *[linux] כדי לדמות DualShock 4 או DualSense, הגדירו DualSense וירטואלי תחת הגדרות ← הרשאות מערכת.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus לא זוהה. התקינו את Nefarius ViGEmBus.
    [macos] הדמיית בקרים אינה זמינה ב־macOS. השתמשו בחיבור ישיר.
   *[linux] כדי לדמות בקר Xbox 360, הגדירו בקרים וירטואליים תחת הגדרות ← הרשאות מערכת.
}

platform-vds-tooltip-ready = { $os ->
    [windows] הדמיית DualSense וירטואלי ב־USB באמצעות usbip-win2
   *[linux] הדמיית DualSense וירטואלי
}

platform-vds-tooltip-missing = { $os ->
    [windows] נדרשת התקנה ידנית של מנהל ההתקן usbip-win2 ‏(vadimgrn/usbip-win2)
    [macos] לא זמין ב־macOS. השתמשו בחיבור ישיר.
   *[linux] הגדירו את ההרשאות תחת הגדרות ← הרשאות מערכת.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] מנהל ההתקן HidHide אינו מותקן
    [macos] הסתרת הבקר הפיזי אינה נתמכת ב־macOS
   *[linux] להסתרת הבקר, הגדירו הרשאות תחת הגדרות ← הרשאות מערכת.
}

platform-cloak-error-prefix = { $os ->
    [windows] שגיאת HidHide
   *[linux] לא ניתן להסתיר את הבקר
}

platform-cloak-tooltip-on = { $os ->
    [windows] ה־DualSense הפיזי מוסתר באמצעות HidHide. לחצו כדי להציג אותו שוב.
   *[linux] ה־DualSense הפיזי מוסתר ממשחקים ומאפליקציות. לחצו כדי להציג אותו שוב.
}

platform-cloak-tooltip-off = { $os ->
    [windows] הסתרת ה־DualSense הפיזי באמצעות HidHide למניעת קלט כפול
    [macos] macOS אינו תומך בהסתרת ה־DualSense הפיזי
   *[linux] הסתרת ה־DualSense הפיזי ממשחקים למניעת קלט כפול
}

platform-audio-device-card-title = { $os ->
    [windows] התקן שמע של Windows (רמקול ומיקרופון)
    [macos] התקן שמע של המערכת (CoreAudio)
   *[linux] התקן שמע של המערכת (PipeWire או PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] מנהל ההתקן usbip-win2 נדרש לרישום התקני שמע וירטואליים ב־Windows.
    [macos] ב־macOS נדרש תוסף CoreAudio HAL ליצירת התקני שמע וירטואליים.
   *[linux] נדרשות הרשאות התקן ליצירת התקני השמע של DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] בחיבור USB, המיקרופון של הבקר פועל כמיקרופון USB רגיל. בחרו ״DualSense Wireless Controller״ כקלט בהגדרות הצליל של Windows או באפליקציה. המד לעיל מציג את עוצמת הקלט של מיקרופון ה־Bluetooth.
    [macos] לשימוש במיקרופון הבקר בחיבור USB, בחרו ״DualSense Wireless Controller״ כהתקן קלט תחת הגדרות המערכת ← צליל או באפליקציה.
   *[linux] לשימוש במיקרופון הבקר בחיבור USB, בחרו ״DualSense Wireless Controller״ כהתקן קלט בהגדרות הצליל או באפליקציה.
}

platform-open-driver-settings = { $os ->
    [windows] פתיחת הגדרות מנהלי התקנים
   *[linux] פתיחת הגדרות הרשאות
}

platform-audio-cloak-warning = { $os ->
    [windows] הסתירו את הבקר הפיזי עם HidHide והפעילו בקר וירטואלי כדי להשתמש במיקרופון Bluetooth בלי ליצור קלט לא רצוי ב־Steam.
    [macos] חברו ב־USB כדי להשתמש במיקרופון של DualSense ישירות בהגדרות הצליל של macOS.
   *[linux] הסתירו את הבקר הפיזי והפעילו בקר וירטואלי כדי להשתמש במיקרופון Bluetooth בלי לשלוח קלט כפול למשחקים. ייתכן ש־Steam Input עדיין יזהה את הבקר.
}

platform-audio-speaker-desc = { $os ->
    [windows] רושם פלט רמקולים בהגדרות הצליל של Windows
    [macos] פלט רמקול וירטואלי. ב־macOS נדרש תוסף CoreAudio HAL.
   *[linux] יוצר פלט רמקול של DualSense ב־PipeWire או ב־PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] רושם קלט מיקרופון בהגדרות הצליל של Windows
    [macos] קלט מיקרופון וירטואלי. ב־macOS נדרש תוסף CoreAudio HAL.
   *[linux] יוצר קלט מיקרופון של DualSense ב־PipeWire או ב־PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] מיקרופון Windows
    [macos] מיקרופון Mac
   *[linux] מיקרופון מערכת
}

platform-sys-mic-toggle-title = { $os ->
    [windows] כפתור המיקרופון שולט במיקרופון של Windows
   *[linux] כפתור המיקרופון שולט במיקרופון המערכת
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] מחליף את מצב ההשתקה של מיקרופון ברירת המחדל ב־Windows ומסנכרן את הנורית הכתומה. השימוש מבטל מיפוי מותאם של כפתור ההשתקה.
    [macos] מחליף את מצב ההשתקה של מיקרופון ברירת המחדל ב־CoreAudio ומסנכרן את הנורית הכתומה. השימוש מבטל מיפוי מותאם של כפתור ההשתקה.
   *[linux] מחליף את מצב ההשתקה של מיקרופון ברירת המחדל ב־PipeWire או ב־PulseAudio ומסנכרן את הנורית הכתומה. השימוש מבטל מיפוי מותאם של כפתור ההשתקה.
}

platform-sys-mic-locked-info = { $os ->
    [windows] כפתור ההשתקה שולט במיקרופון Windows. השביתו את האפשרות שמעל כדי לשנות את המיפוי או הקיצור שלו.
   *[linux] כפתור ההשתקה שולט במיקרופון המערכת. השביתו את האפשרות שמעל כדי לשנות את המיפוי או הקיצור שלו.
}

platform-hotkey-record-prompt = { $os ->
    [windows] לחצו על מקש כלשהו… (Esc לביטול)
   *[linux] לחצו על מקש כלשהו בחלון זה… (Esc לביטול)
}

platform-macro-step-record-prompt = { $os ->
    [windows] לחצו על המקש לשלב זה… (Esc לביטול)
   *[linux] לחצו על המקש לשלב זה בחלון זה… (Esc לביטול)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] מציג את רמת הטעינה בסמל נפרד בזמן שבקר מחובר. הצמידו את הסמל פעם אחת כדי שיוסתר אוטומטית בניתוק.
    [macos] מציג את רמת הטעינה בסמל נפרד בשורת התפריטים בזמן שבקר מחובר.
   *[linux] מציג את רמת הטעינה בסמל נפרד באזור ההודעות בזמן שבקר מחובר.
}

platform-run-at-startup-title = { $os ->
    [windows] הפעלה עם Windows
   *[linux] הפעלה בכניסה למערכת
}

platform-run-at-startup-desc = { $os ->
    [windows] מפעיל את DSMaster אוטומטית בכניסה ל־Windows
    [macos] מפעיל את DSMaster אוטומטית בכניסה ל־macOS
   *[linux] מפעיל את DSMaster אוטומטית בכניסה למערכת
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] שגיאה ברישום ההפעלה
    [macos] שגיאה בפריט פתיחה
   *[linux] שגיאת הפעלה אוטומטית
}

platform-drivers-card-title = { $os ->
    [windows] מנהלי התקנים של המערכת
   *[linux] הרשאות מערכת
}

platform-settings-subtitle = { $os ->
    [windows] הפעלה, התראות, שילובים, מנהלי התקנים ותצורה מקומית
   *[linux] הפעלה, התראות, שילובים, הרשאות מערכת ותצורה מקומית
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] נגישות
   *[linux] בקרים וירטואליים
}

platform-vigem-row-desc = { $os ->
    [windows] מדמה בקרי Xbox 360 ו־DualShock 4 וירטואליים
    [macos] נדרשת לשם שליחת קלט עכבר, מקלדת ומקשי מדיה מכפתורים שמופו מחדש
   *[linux] מאפשר לדמות בקר Xbox 360, עכבר ומקלדת
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] ניטור קלט
   *[linux] גישה לבקר
}

platform-hidhide-row-desc = { $os ->
    [windows] מסתיר את ה־DualSense הפיזי כדי למנוע קלט כפול
    [macos] נדרש לקריאת הקלט של DualSense דרך USB ו־Bluetooth
   *[linux] מאפשר ל־DSMaster לקרוא את הקלט של DualSense ולהסתיר את הבקר ממשחקים כדי למנוע קלט כפול
}

platform-hidhide-row-desc-arm64 = מסתיר את ה־DualSense הפיזי למניעת קלט כפול · התקנה ידנית ב־ARM64 (פותח את המדריך)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] בקרים וירטואליים והסתרה
   *[linux] DualSense וירטואלי
}

platform-vds-row-desc = { $os ->
    [windows] מארח USB וירטואלי לדימוי DualSense. השתמשו בחיבור ישיר במשחקים עם הגנה מחמירה נגד רמאות.
    [macos] הדמיית Xbox 360, ‏DS4 או DualSense והסתרת בקרים אינן זמינות ב־macOS. השתמשו בחיבור ישיר.
   *[linux] מאפשר לדמות DualShock 4 או DualSense. השתמשו בחיבור ישיר במשחקים עם הגנה מחמירה נגד רמאות.
}

platform-driver-install-button = { $os ->
    [windows] התקנה
    [macos] פתיחת הגדרות המערכת
   *[linux] הגדרת הרשאות
}

platform-driver-status-ok = { $os ->
    [windows] מותקן
    [macos] הוענקה
   *[linux] מוכן
}

platform-driver-status-missing = { $os ->
    [windows] חסר
    [macos] לא הוענקה
   *[linux] אין גישה
}

platform-driver-phase-downloading = { $os ->
    [windows] מוריד…
    [macos] פותח…
   *[linux] מכין…
}

platform-driver-phase-running = { $os ->
    [windows] מתקין…
    [macos] פותח…
   *[linux] מאשר…
}

platform-drivers-missing-hint = { $os ->
    [windows] לחצו על ״התקנה״ ליד מנהל התקן חסר כדי להפעיל את המתקין הרשמי
    [macos] פתחו את הגדרות המערכת והעניקו ל־DSMaster הרשאות לניטור קלט ולנגישות
   *[linux] הגדירו הרשאות כדי לתת ל־DSMaster גישה לבקר. תתבקשו להזין סיסמה פעם אחת.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] מצב מנהלי ההתקנים עודכן
   *[linux] מצב ההרשאות עודכן
}

platform-custom-popup-desc = { $os ->
    [windows] מציג התראה צפה של DSMaster במקום התראות ברירת המחדל של Windows
    [macos] מציג התראות על מצב הבקר עם צליל אופציונלי
   *[linux] מציג התראה צפה של DSMaster במקום ההתראות הרגילות בשולחן העבודה
}

platform-driver-install-started = { $os ->
    [windows] מוריד את תוכנית ההתקנה של { $name }…
    [macos] פותח את הגדרות המערכת…
   *[linux] מכין את הרשאות ההתקן…
}

platform-driver-install-running = { $os ->
    [windows] מפעיל את תוכנית ההתקנה של { $name }…
    [macos] פותח את ״פרטיות ואבטחה״ בהגדרות המערכת…
   *[linux] ממתין לסיסמה…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } הותקן. הפעילו את DSMaster מחדש כדי להפעיל Xbox 360 ו־DS4.
    [macos] הגדרות המערכת נפתחו. העניקו הרשאה והפעילו את DSMaster מחדש אם תתבקשו.
   *[linux] ההרשאות מוכנות. חברו את הבקר מחדש כדי להחיל אותן.
}

platform-driver-installed = { $os ->
    [windows] { $name } הותקן
    [macos] הגדרות המערכת נפתחו. העניקו הרשאה והפעילו את DSMaster מחדש אם תתבקשו.
   *[linux] ההרשאות מוכנות. חברו את הבקר מחדש כדי להחיל אותן.
}

platform-driver-install-incomplete = { $os ->
    [windows] תוכנית ההתקנה של { $name } נסגרה. בדקו שוב או הפעילו מחדש את המחשב אם תתבקשו.
    [macos] הגדרות המערכת נפתחו. העניקו ל־DSMaster הרשאות ניטור קלט ונגישות.
   *[linux] ההגדרה הושלמה אך הגישה עדיין לא פעילה. חברו את הבקר מחדש או היכנסו שוב למערכת ובדקו שוב.
}

platform-driver-install-failed = { $os ->
    [windows] ההתקנה של { $name } נכשלה: { $err }
   *[linux] הגדרת ההרשאות נכשלה: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] מוריד את תוכנית ההתקנה הרשמית של { $name }…
    [macos] פותח את הגדרות המערכת…
   *[linux] מכין את הגדרת ההרשאות…
}

platform-driver-footer-running = { $os ->
    [windows] השלימו את התקנת { $name } כדי להמשיך
    [macos] אפשרו ל־DSMaster גישה תחת הגדרות המערכת ← פרטיות ואבטחה
   *[linux] הזינו סיסמה כאשר תתבקשו כדי לסיים את ההגדרה
}

action-select = בחירה…
notice-tray-unavailable-minimized = אזור ההודעות לא זוהה. החלון מוזער.
notice-reset-to-default = ערך ברירת המחדל שוחזר
