settings-title = सेटिंग्स

settings-tab-general = सामान्य
settings-tab-drivers = { $os ->
    [windows] ड्राइवर
   *[linux] अनुमतियाँ
}
settings-tab-integrations = इंटीग्रेशन
settings-tab-updates = अपडेट और डेटा

settings-language-title = भाषा
settings-language-desc = DSMaster की इंटरफ़ेस भाषा चुनें
settings-language-system = सिस्टम की भाषा

enum-theme-dark = गहरा
enum-theme-light = हल्का
enum-theme-system = सिस्टम के अनुसार

enum-appear-auto-white = ऑटो (सफ़ेद)
enum-appear-auto-black = ऑटो (काला)
enum-appear-ds-white = DS सफ़ेद
enum-appear-ds-black = DS काला
enum-appear-edge-white = Edge सफ़ेद
enum-appear-edge-black = Edge काला

settings-appearance-title = दिखावट
settings-appearance-subtitle = रंग पैलेट, हाइलाइट रंग, सिस्टम थीम और सूचना में कंट्रोलर की तस्वीर
settings-appearance-mode = दिखावट मोड
settings-appearance-mode-desc = गहरी, हल्की या सिस्टम के अनुसार थीम चुनें
settings-palette-title = रंग पैलेट
settings-palette-desc = हर कार्ड उस पैलेट में DSMaster का प्रीव्यू दिखाता है।
settings-accent-title = हाइलाइट का रंग
settings-accent-default-tip = { $palette } का हाइलाइट रंग ({ $accent }) इस्तेमाल करें
settings-accent-lightbar = लाइट बार
settings-accent-lightbar-tip = सक्रिय प्रोफ़ाइल के लाइट बार का रंग उचित कॉन्ट्रास्ट के साथ इस्तेमाल करें
settings-accent-desc-lightbar-active = सक्रिय प्रोफ़ाइल के लाइट बार का रंग इस्तेमाल हो रहा है, कॉन्ट्रास्ट समायोजित है
settings-accent-desc-lightbar-fallback = पैलेट का डिफ़ॉल्ट रंग इस्तेमाल हो रहा है। लाइटिंग में स्थिर या प्रतिक्रियाशील लाइट बार रंग चालू करें।
settings-accent-desc-default = सक्रिय पैलेट का हाइलाइट रंग इस्तेमाल हो रहा है
settings-accent-desc-custom = स्विच, स्लाइडर, सक्रिय टैब और फ़ोकस की सीमाओं पर लागू होता है
settings-popup-art-title = सूचना में कंट्रोलर की तस्वीर
settings-popup-art-desc = DualSense या Edge की अपने आप पहचान करता है। आप सफ़ेद, काला या कोई मॉडल चुन सकते हैं।
settings-reduce-motion-title = ऐनिमेशन कम करें
settings-reduce-motion-desc = कंट्रोल की गति, कार्ड के क्रमिक ऐनिमेशन और इंटरफ़ेस के हल्के ट्रांज़िशन बंद करें

settings-startup-title = स्टार्टअप और सिस्टम ट्रे
settings-no-tray-title = सिस्टम ट्रे नहीं मिली
settings-no-tray-body = विंडो बंद करने पर DSMaster बंद हो जाएगा।
settings-work-bg-title = बैकग्राउंड में चलाएँ
settings-work-bg-desc = विंडो बंद करने पर सिस्टम ट्रे में चलता रहेगा
settings-start-min-title = मिनिमाइज़ करके शुरू करें
settings-start-min-desc = बिना विंडो दिखाए सीधे सिस्टम ट्रे में शुरू होता है
settings-sep-batt-title = बैटरी का अलग आइकन
settings-hide-to-tray = सिस्टम ट्रे में छिपाएँ

settings-drivers-recheck = फिर से जाँचें
settings-drivers-finishing = पूरा हो रहा है…
settings-drivers-refreshing = { $name } की स्थिति रीफ़्रेश हो रही है…
settings-drivers-installing-title = { $os ->
    [windows] ड्राइवर इंस्टॉल हो रहा है
   *[linux] अनुमतियाँ सेट हो रही हैं
}
settings-drivers-action-rec = कार्रवाई सुझाई गई
settings-drivers-not-supported = समर्थित नहीं है
settings-active-hw-title = सक्रिय डिवाइस
settings-active-hw-desc = USB या ब्लूटूथ से मिले कंट्रोलर
settings-active-hw-none = कोई कंट्रोलर नहीं मिला
settings-active-hw-multi = { $count } जुड़े हैं · { $model } ({ $transport })

settings-notif-title = सूचनाएँ
settings-notif-test = पॉपअप जाँचें
settings-notif-desktop-title = डेस्कटॉप सूचनाएँ
settings-notif-desktop-desc = कंट्रोलर जुड़ने, डिस्कनेक्ट होने या कम बैटरी पर सूचना दिखाएँ
settings-notif-custom-title = कस्टम पॉपअप सूचनाएँ
settings-notif-sound-title = कस्टम पॉपअप ध्वनि
settings-notif-sound-desc = कंट्रोलर पॉपअप दिखाई देने पर चुनी हुई ध्वनि बजाएँ
settings-notif-vol-label = पॉपअप ध्वनि की आवाज़
settings-notif-size-title = कस्टम पॉपअप का आकार
settings-notif-size-desc = मौजूदा स्केल: { $scale }%
settings-notif-conn-title = कनेक्शन जुड़ने और कटने की सूचनाएँ
settings-notif-conn-desc = DualSense जुड़ने या डिस्कनेक्ट होने पर सूचना दें
settings-notif-low-title = कम बैटरी की सूचनाएँ
settings-notif-low-desc = बैटरी तय सीमा तक गिरने पर चेतावनी दें

settings-integrations-title = इंटीग्रेशन (CemuHook और DSX मॉड)
settings-dsu-title = CemuHook / DSU सर्वर
settings-dsu-desc = कैलिब्रेटेड जायरो और एक्सेलरोमीटर डेटा और टचपैड डेटा एमुलेटर (Cemu, Dolphin, Ryujinx, RPCS3) को भेजें
settings-dsu-listening = { $clients ->
    [one] 127.0.0.1:{ $port } पर सुन रहा है · 1 क्लाइंट
   *[other] 127.0.0.1:{ $port } पर सुन रहा है · { $clients } क्लाइंट
}
settings-starting-on-port = पोर्ट { $port } पर शुरू हो रहा है
settings-dsx-title = DSX UDP मॉड सर्वर
settings-dsx-desc = DSX के UDP पोर्ट (6969) पर सुनता है ताकि गेम मॉड अडैप्टिव ट्रिगर और एलईडी नियंत्रित कर सकें
settings-dsx-state-active = मॉड का नियंत्रण सक्रिय है
settings-dsx-state-waiting = मॉड की प्रतीक्षा है
settings-dsx-listening = 127.0.0.1:{ $port } पर सुन रहा है · { $state } ({ $packets } पैकेट)
settings-dsx-reset-btn = मॉड का नियंत्रण हटाएँ
settings-dsx-reset-notice = DSX मॉड का नियंत्रण हटा दिया गया

settings-updates-title = अपडेट
settings-updates-checking = जाँच हो रही है…
settings-updates-updating = अपडेट हो रहा है…
settings-updates-check-now = अभी जाँचें
settings-updates-ready = DSMaster v{ $version } तैयार है
settings-updates-verified = GitHub Releases के SHA-256 चेकसम से सत्यापित।
settings-updates-auto-title = स्टार्टअप पर अपडेट जाँचें
settings-updates-auto-desc = बैकग्राउंड में GitHub Releases पर DSMaster के नए वर्शन खोजें
settings-updates-installed-title = इंस्टॉल किया गया वर्शन
settings-updates-installed-desc = स्रोत: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = कॉन्फ़िगरेशन और डेटा
settings-config-subtitle = प्रोफ़ाइलें और ऐप की सेटिंग्स डिवाइस पर TOML फ़ॉर्मैट में सहेजी जाती हैं
settings-config-open-folder = कॉन्फ़िगरेशन फ़ोल्डर खोलें
settings-config-open-failed = फ़ोल्डर नहीं खुल सका: { $err }
settings-config-reload = डिस्क से फिर लोड करें
settings-config-reloaded = कॉन्फ़िगरेशन फिर से लोड हो गया
settings-config-reset = सभी सेटिंग्स रीसेट करें
settings-config-reset-done = डिफ़ॉल्ट सेटिंग्स बहाल हो गईं

updater-available-notice = अपडेट उपलब्ध है: v{ $version }
updater-up-to-date = अप-टू-डेट
updater-up-to-date-notice = DSMaster v{ $version } अप-टू-डेट है
updater-downloading = DSMaster v{ $version } डाउनलोड हो रहा है…
updater-verifying = v{ $version } का SHA-256 चेकसम सत्यापित हो रहा है…
updater-extracting = DSMaster v{ $version } एक्सट्रैक्ट हो रहा है…
updater-failed = अपडेट विफल: { $err }
updater-phase-downloading = डाउनलोड हो रहा है…
updater-phase-verifying = सत्यापित हो रहा है…
updater-phase-extracting = एक्सट्रैक्ट हो रहा है…
updater-phase-restarting = रीस्टार्ट हो रहा है…
updater-phase-failed = विफल

updater-checking-releases = GitHub Releases की जाँच हो रही है…
