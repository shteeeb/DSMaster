settings-title = הגדרות

settings-tab-general = כללי
settings-tab-drivers = { $os ->
    [windows] מנהלי התקנים
   *[linux] הרשאות
}
settings-tab-integrations = שילובים
settings-tab-updates = עדכונים ונתונים

settings-language-title = שפה
settings-language-desc = בחירת שפת התצוגה של DSMaster
settings-language-system = שפת המערכת

enum-theme-dark = כהה
enum-theme-light = בהיר
enum-theme-system = לפי המערכת

enum-appear-auto-white = אוטומטי (לבן)
enum-appear-auto-black = אוטומטי (שחור)
enum-appear-ds-white = DS לבן
enum-appear-ds-black = DS שחור
enum-appear-edge-white = Edge לבן
enum-appear-edge-black = Edge שחור

settings-appearance-title = מראה
settings-appearance-subtitle = לוח צבעים, צבע הדגשה, ערכת נושא מערכתית ואיור הבקר בהתראות
settings-appearance-mode = מצב תצוגה
settings-appearance-mode-desc = מעבר בין תצוגה כהה, בהירה או מותאמת למערכת
settings-palette-title = לוח צבעים
settings-palette-desc = כל כרטיס מציג תצוגה מקדימה של DSMaster בלוח הצבעים המתאים.
settings-accent-title = צבע הדגשה
settings-accent-default-tip = שימוש בצבע ההדגשה של { $palette } ‏({ $accent })
settings-accent-lightbar = פס תאורה
settings-accent-lightbar-tip = שימוש בצבע פס התאורה של הפרופיל הפעיל עם ניגודיות מותאמת
settings-accent-desc-lightbar-active = צבע פס התאורה מהפרופיל הפעיל, לאחר התאמת הניגודיות
settings-accent-desc-lightbar-fallback = נעשה שימוש בצבע ברירת המחדל. הפעילו בתאורה צבע קבוע או מגיב לפס התאורה.
settings-accent-desc-default = נעשה שימוש בצבע ההדגשה של לוח הצבעים הפעיל
settings-accent-desc-custom = מוחל על מתגים, מחוונים, לשוניות פעילות ומסגרות מיקוד
settings-popup-art-title = איור הבקר בהתראות
settings-popup-art-desc = מזהה DualSense או Edge אוטומטית. אפשר לבחור לבן, שחור או דגם מסוים.
settings-reduce-motion-title = הפחתת תנועה
settings-reduce-motion-desc = משבית תנועת פקדים, הופעה מדורגת של כרטיסים ומעברים עדינים

settings-startup-title = הפעלה ואזור ההודעות
settings-no-tray-title = אזור ההודעות לא זוהה
settings-no-tray-body = סגירת החלון תסגור את DSMaster.
settings-work-bg-title = הפעלה ברקע
settings-work-bg-desc = משאיר את DSMaster פועל באזור ההודעות לאחר סגירת החלון
settings-start-min-title = הפעלה ממוזערת
settings-start-min-desc = מפעיל את DSMaster באזור ההודעות ללא פתיחת חלון
settings-sep-batt-title = סמל סוללה נפרד
settings-hide-to-tray = הסתרה באזור ההודעות

settings-drivers-recheck = בדיקה מחדש
settings-drivers-finishing = מסיים…
settings-drivers-refreshing = מעדכן את המצב של { $name }…
settings-drivers-installing-title = { $os ->
    [windows] מתקין מנהל התקן
   *[linux] מגדיר הרשאות
}
settings-drivers-action-rec = פעולה מומלצת
settings-drivers-not-supported = לא נתמך
settings-active-hw-title = חומרה פעילה
settings-active-hw-desc = בקרים שזוהו בחיבור USB או Bluetooth
settings-active-hw-none = לא זוהו בקרים
settings-active-hw-multi = בקרים מחוברים: { $count } · { $model } ‏({ $transport })

settings-notif-title = התראות
settings-notif-test = בדיקת התראה
settings-notif-desktop-title = התראות שולחן עבודה
settings-notif-desktop-desc = מציג התראה כאשר בקר מתחבר, מתנתק או כשרמת הטעינה שלו נמוכה
settings-notif-custom-title = התראות צפות מותאמות אישית
settings-notif-sound-title = צליל התראה מותאם אישית
settings-notif-sound-desc = משמיע את הצליל שנבחר כשהתראת הבקר מופיעה
settings-notif-vol-label = עוצמת צליל ההתראה
settings-notif-size-title = גודל ההתראה המותאמת
settings-notif-size-desc = קנה מידה נוכחי: { $scale }%
settings-notif-conn-title = התראות חיבור וניתוק
settings-notif-conn-desc = הצגת התראה כאשר DualSense מתחבר או מתנתק
settings-notif-low-title = התראות סוללה חלשה
settings-notif-low-desc = הצגת אזהרה כשמצב הסוללה מגיע לסף שהוגדר

settings-integrations-title = שילובים (CemuHook ומודים של DSX)
settings-dsu-title = שרת CemuHook / DSU
settings-dsu-desc = שולח נתונים מכוילים מהג׳יירו וממד התאוצה, וכן נתוני משטח המגע, לאמולטורים (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] מאזין בכתובת ‎127.0.0.1:{ $port }‎ · לקוח אחד
   *[other] מאזין בכתובת ‎127.0.0.1:{ $port }‎ · לקוחות: { $clients }
}
settings-starting-on-port = מופעל ביציאה { $port }
settings-dsx-title = שרת UDP למודים של DSX
settings-dsx-desc = מאזין ביציאת UDP של DSX ‏(6969) כדי שמודים יוכלו לשלוט בהדקים האדפטיביים ובנוריות
settings-dsx-state-active = שליטה של מוד פעילה
settings-dsx-state-waiting = ממתין למודים
settings-dsx-listening = מאזין בכתובת ‎127.0.0.1:{ $port }‎ · { $state } (מנות: { $packets })
settings-dsx-reset-btn = ביטול השליטה של המוד
settings-dsx-reset-notice = השליטה של המוד מ־DSX בוטלה

settings-updates-title = עדכונים
settings-updates-checking = בודק עדכונים…
settings-updates-updating = מעדכן…
settings-updates-check-now = בדיקה כעת
settings-updates-ready = DSMaster v{ $version } מוכן
settings-updates-verified = אומת באמצעות סכומי הביקורת SHA-256 מ־GitHub Releases.
settings-updates-auto-title = בדיקת עדכונים בעת ההפעלה
settings-updates-auto-desc = בודק ברקע אם קיימות גרסאות חדשות ב־GitHub Releases
settings-updates-installed-title = גרסה מותקנת
settings-updates-installed-desc = מקור: GitHub Releases ‏(tassak-dozu/DSMaster)

settings-config-title = תצורה ונתונים
settings-config-subtitle = פרופילים והעדפות האפליקציה נשמרים מקומית בפורמט TOML
settings-config-open-folder = פתיחת תיקיית התצורה
settings-config-open-failed = פתיחת התיקייה נכשלה: { $err }
settings-config-reload = טעינה מחדש מהדיסק
settings-config-reloaded = התצורה נטענה מחדש
settings-config-reset = איפוס כל ההגדרות
settings-config-reset-done = ההגדרות אופסו לברירות המחדל

updater-available-notice = עדכון זמין: v{ $version }
updater-up-to-date = מעודכן
updater-up-to-date-notice = DSMaster v{ $version } מעודכן
updater-downloading = מוריד את DSMaster v{ $version }…
updater-verifying = מאמת את סכום הביקורת SHA-256 של v{ $version }…
updater-extracting = מחלץ את DSMaster v{ $version }…
updater-failed = העדכון נכשל: { $err }
updater-phase-downloading = מוריד…
updater-phase-verifying = מאמת…
updater-phase-extracting = מחלץ…
updater-phase-restarting = מפעיל מחדש…
updater-phase-failed = נכשל

updater-checking-releases = בודק ב־GitHub Releases…
