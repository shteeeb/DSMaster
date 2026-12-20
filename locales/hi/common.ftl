app-name = DSMaster

action-cancel = रद्द करें
action-save = सहेजें
action-close = बंद करें
action-apply = लागू करें
action-reset = रीसेट करें
action-delete = मिटाएँ
action-remove = हटाएँ
action-add = जोड़ें
action-browse = ब्राउज़ करें
action-open = खोलें
action-copy = कॉपी करें
action-copied = कॉपी हो गया
action-done = पूर्ण
action-confirm = पुष्टि करें
action-enable = सक्षम करें
action-disable = अक्षम करें
action-refresh = रीफ़्रेश करें
action-retry = फिर से कोशिश करें
action-dismiss = सूचना बंद करें
action-dismiss-esc = सूचना बंद करें (Esc)
action-disconnect = कनेक्शन काटें
action-later = बाद में
action-not-now = अभी नहीं
action-import = इंपोर्ट करें

state-on = चालू
state-off = बंद
state-enabled = सक्षम
state-disabled = अक्षम
state-auto = स्वचालित
state-none = कोई नहीं
state-default = डिफ़ॉल्ट
state-active = सक्रिय
state-ready = तैयार
state-idle = निष्क्रिय
state-connected = जुड़ा है
state-disconnected = कनेक्शन कटा है
state-unknown = अज्ञात
state-charging = चार्ज हो रहा है

emu-passthrough = सीधा कनेक्शन
emu-off = बंद
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = ब्लूटूथ ऑडियो
audio-route-bt-haptics = ब्लूटूथ हैप्टिक्स
audio-route-headset = हेडसेट
audio-route-usb = USB ऑडियो
audio-route-idle = निष्क्रिय

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 नहीं मिला। वर्चुअल DualSense के लिए vadimgrn/usbip-win2 इंस्टॉल करें।
    [macos] macOS पर वर्चुअल DualSense उपलब्ध नहीं है। सीधा कनेक्शन इस्तेमाल करें।
   *[linux] DualShock 4 या DualSense का एमुलेशन करने के लिए सेटिंग्स → सिस्टम की अनुमतियाँ में वर्चुअल DualSense सेट करें।
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus नहीं मिला। Nefarius ViGEmBus इंस्टॉल करें।
    [macos] macOS पर वर्चुअल कंट्रोलर का एमुलेशन उपलब्ध नहीं है। सीधा कनेक्शन इस्तेमाल करें।
   *[linux] Xbox 360 कंट्रोलर का एमुलेशन करने के लिए सेटिंग्स → सिस्टम की अनुमतियाँ में वर्चुअल कंट्रोलर सेट करें।
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 से वर्चुअल USB DualSense का एमुलेशन करें
   *[linux] वर्चुअल DualSense का एमुलेशन करें
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 ड्राइवर (vadimgrn/usbip-win2) की मैन्युअल स्थापना ज़रूरी है
    [macos] macOS पर उपलब्ध नहीं है। सीधा कनेक्शन इस्तेमाल करें।
   *[linux] सेटिंग्स → सिस्टम की अनुमतियाँ में अनुमतियाँ सेट करें।
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide ड्राइवर इंस्टॉल नहीं है
    [macos] macOS पर वास्तविक कंट्रोलर नहीं छिपाया जा सकता
   *[linux] कंट्रोलर छिपाने के लिए सेटिंग्स → सिस्टम की अनुमतियाँ में अनुमतियाँ सेट करें।
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide में गड़बड़ी
   *[linux] कंट्रोलर नहीं छिपाया जा सका
}

platform-cloak-tooltip-on = { $os ->
    [windows] वास्तविक DualSense को HidHide ने छिपाया है। दिखाने के लिए क्लिक करें।
   *[linux] वास्तविक DualSense गेम और ऐप से छिपा है। दिखाने के लिए क्लिक करें।
}

platform-cloak-tooltip-off = { $os ->
    [windows] दोहरा इनपुट रोकने के लिए वास्तविक DualSense को HidHide से छिपाएँ
    [macos] macOS पर वास्तविक DualSense नहीं छिपाया जा सकता
   *[linux] दोहरा इनपुट रोकने के लिए वास्तविक DualSense को गेम से छिपाएँ
}

platform-audio-device-card-title = { $os ->
    [windows] Windows ऑडियो डिवाइस (स्पीकर और माइक)
    [macos] सिस्टम ऑडियो डिवाइस (CoreAudio)
   *[linux] सिस्टम ऑडियो डिवाइस (PipeWire या PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Windows में वर्चुअल ऑडियो डिवाइस रजिस्टर करने के लिए usbip-win2 ड्राइवर ज़रूरी है।
    [macos] macOS पर वर्चुअल सिस्टम ऑडियो डिवाइस बनाने के लिए CoreAudio HAL प्लग-इन ज़रूरी है।
   *[linux] DualSense ऑडियो डिवाइस बनाने के लिए डिवाइस की अनुमतियाँ ज़रूरी हैं।
}

platform-usb-mic-note = { $os ->
    [windows] USB से जुड़े होने पर कंट्रोलर का माइक साधारण USB माइक की तरह काम करता है। Windows की साउंड सेटिंग्स या अपने ऐप में इनपुट के तौर पर “DualSense Wireless Controller” चुनें। ऊपर का मीटर ब्लूटूथ माइक का स्तर दिखाता है।
    [macos] USB से कंट्रोलर का माइक इस्तेमाल करने के लिए सिस्टम सेटिंग्स → साउंड या अपने ऐप में इनपुट के तौर पर “DualSense Wireless Controller” चुनें।
   *[linux] USB से कंट्रोलर का माइक इस्तेमाल करने के लिए साउंड सेटिंग्स या अपने ऐप में इनपुट के तौर पर “DualSense Wireless Controller” चुनें।
}

platform-open-driver-settings = { $os ->
    [windows] ड्राइवर सेटिंग्स खोलें
   *[linux] अनुमतियों की सेटिंग्स खोलें
}

platform-audio-cloak-warning = { $os ->
    [windows] ब्लूटूथ माइक इस्तेमाल करते समय Steam में अनचाहा इनपुट रोकने के लिए वास्तविक कंट्रोलर को HidHide से छिपाएँ और वर्चुअल कंट्रोलर चालू करें।
    [macos] DualSense माइक सीधे macOS की साउंड सेटिंग्स में इस्तेमाल करने के लिए USB से कनेक्ट करें।
   *[linux] दोहरे गेम इनपुट से बचते हुए ब्लूटूथ माइक इस्तेमाल करने के लिए वास्तविक कंट्रोलर छिपाएँ और वर्चुअल कंट्रोलर चालू करें। Steam Input अभी भी कंट्रोलर देख सकता है।
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows की साउंड सेटिंग्स में स्पीकर आउटपुट रजिस्टर करता है
    [macos] वर्चुअल स्पीकर आउटपुट। macOS पर CoreAudio HAL प्लग-इन ज़रूरी है।
   *[linux] PipeWire या PulseAudio में DualSense स्पीकर आउटपुट बनाता है
}

platform-audio-mic-desc = { $os ->
    [windows] Windows की साउंड सेटिंग्स में माइक्रोफ़ोन इनपुट रजिस्टर करता है
    [macos] वर्चुअल माइक्रोफ़ोन इनपुट। macOS पर CoreAudio HAL प्लग-इन ज़रूरी है।
   *[linux] PipeWire या PulseAudio में DualSense माइक्रोफ़ोन इनपुट बनाता है
}

platform-sys-mic-badge = { $os ->
    [windows] Windows माइक
    [macos] Mac माइक
   *[linux] सिस्टम माइक
}

platform-sys-mic-toggle-title = { $os ->
    [windows] माइक बटन Windows का माइक नियंत्रित करता है
   *[linux] माइक बटन सिस्टम का माइक नियंत्रित करता है
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows के डिफ़ॉल्ट माइक का म्यूट बदलता है और नारंगी LED सिंक करता है। म्यूट बटन की कस्टम मैपिंग बंद हो जाती है।
    [macos] डिफ़ॉल्ट CoreAudio माइक का म्यूट बदलता है और नारंगी LED सिंक करता है। म्यूट बटन की कस्टम मैपिंग बंद हो जाती है।
   *[linux] डिफ़ॉल्ट PipeWire या PulseAudio माइक का म्यूट बदलता है और नारंगी LED सिंक करता है। म्यूट बटन की कस्टम मैपिंग बंद हो जाती है।
}

platform-sys-mic-locked-info = { $os ->
    [windows] म्यूट बटन Windows के माइक को नियंत्रित कर रहा है। मैपिंग या शॉर्टकट बदलने के लिए ऊपर का विकल्प बंद करें।
   *[linux] म्यूट बटन सिस्टम के माइक को नियंत्रित कर रहा है। मैपिंग या शॉर्टकट बदलने के लिए ऊपर का विकल्प बंद करें।
}

platform-hotkey-record-prompt = { $os ->
    [windows] कोई भी कुंजी दबाएँ… (रद्द करने के लिए Esc)
   *[linux] इस विंडो में कोई भी कुंजी दबाएँ… (रद्द करने के लिए Esc)
}

platform-macro-step-record-prompt = { $os ->
    [windows] इस चरण की कुंजी दबाएँ… (रद्द करने के लिए Esc)
   *[linux] इस विंडो में इस चरण की कुंजी दबाएँ… (रद्द करने के लिए Esc)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] कंट्रोलर जुड़ा होने पर बैटरी स्तर अलग ट्रे आइकन में दिखाएँ। डिस्कनेक्ट होने पर उसे अपने आप छिपाने के लिए आइकन एक बार पिन करें।
    [macos] कंट्रोलर जुड़ा होने पर बैटरी स्तर अलग मेनू बार आइकन में दिखाएँ।
   *[linux] कंट्रोलर जुड़ा होने पर बैटरी स्तर अलग ट्रे आइकन में दिखाएँ।
}

platform-run-at-startup-title = { $os ->
    [windows] Windows के साथ शुरू करें
   *[linux] लॉग इन पर शुरू करें
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows में साइन इन करते समय DSMaster अपने आप शुरू करें
    [macos] macOS में लॉग इन करते समय DSMaster अपने आप शुरू करें
   *[linux] लॉग इन करते समय DSMaster अपने आप शुरू करें
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] स्टार्टअप रजिस्ट्री में गड़बड़ी
    [macos] लॉगइन आइटम में गड़बड़ी
   *[linux] अपने आप शुरू करने में गड़बड़ी
}

platform-drivers-card-title = { $os ->
    [windows] सिस्टम ड्राइवर
   *[linux] सिस्टम की अनुमतियाँ
}

platform-settings-subtitle = { $os ->
    [windows] ऐप स्टार्टअप, सूचनाएँ, इंटीग्रेशन, सिस्टम ड्राइवर और लोकल कॉन्फ़िगरेशन
   *[linux] ऐप स्टार्टअप, सूचनाएँ, इंटीग्रेशन, सिस्टम अनुमतियाँ और लोकल कॉन्फ़िगरेशन
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] ऐक्सेसिबिलिटी
   *[linux] वर्चुअल कंट्रोलर
}

platform-vigem-row-desc = { $os ->
    [windows] वर्चुअल Xbox 360 और DualShock 4 कंट्रोलर का एमुलेशन करता है
    [macos] कंट्रोलर से माउस, कीबोर्ड और मीडिया कुंजियों के इनपुट भेजने के लिए ज़रूरी है
   *[linux] Xbox 360 कंट्रोलर, माउस और कीबोर्ड का एमुलेशन संभव बनाता है
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] इनपुट मॉनिटरिंग
   *[linux] कंट्रोलर का ऐक्सेस
}

platform-hidhide-row-desc = { $os ->
    [windows] दोहरा इनपुट रोकने के लिए वास्तविक DualSense छिपाता है
    [macos] USB और ब्लूटूथ से DualSense का इनपुट पढ़ने के लिए ज़रूरी है
   *[linux] DSMaster को DualSense का इनपुट पढ़ने और उसे गेम से छिपाने देता है, ताकि इनपुट दो बार न जाए
}

platform-hidhide-row-desc-arm64 = दोहरा इनपुट रोकने के लिए वास्तविक DualSense छिपाता है · ARM64 पर मैन्युअल स्थापना (गाइड खुलेगी)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] वर्चुअल कंट्रोलर और कंट्रोलर छिपाना
   *[linux] वर्चुअल DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense एमुलेशन के लिए वर्चुअल USB होस्ट। सख़्त एंटी-चीट वाले गेम में सीधा कनेक्शन इस्तेमाल करें।
    [macos] macOS पर Xbox 360, DS4 या DualSense का एमुलेशन और कंट्रोलर छिपाने की सुविधा उपलब्ध नहीं हैं। सीधा कनेक्शन इस्तेमाल करें।
   *[linux] DualShock 4 या DualSense का एमुलेशन संभव बनाता है। सख़्त एंटी-चीट वाले गेम में सीधा कनेक्शन इस्तेमाल करें।
}

platform-driver-install-button = { $os ->
    [windows] इंस्टॉल करें
    [macos] सिस्टम सेटिंग्स खोलें
   *[linux] अनुमतियाँ सेट करें
}

platform-driver-status-ok = { $os ->
    [windows] इंस्टॉल किया गया
    [macos] अनुमति मिली
   *[linux] तैयार
}

platform-driver-status-missing = { $os ->
    [windows] इंस्टॉल नहीं है
    [macos] अनुमति नहीं मिली
   *[linux] ऐक्सेस नहीं है
}

platform-driver-phase-downloading = { $os ->
    [windows] डाउनलोड हो रहा है…
    [macos] खुल रहा है…
   *[linux] तैयारी हो रही है…
}

platform-driver-phase-running = { $os ->
    [windows] इंस्टॉल हो रहा है…
    [macos] खुल रहा है…
   *[linux] प्रमाणीकरण हो रहा है…
}

platform-drivers-missing-hint = { $os ->
    [windows] किसी ड्राइवर का आधिकारिक इंस्टॉलर चलाने के लिए उसके पास «इंस्टॉल करें» चुनें
    [macos] सिस्टम सेटिंग्स खोलकर DSMaster को इनपुट मॉनिटरिंग और ऐक्सेसिबिलिटी की अनुमतियाँ दें
   *[linux] DSMaster को कंट्रोलर का ऐक्सेस देने के लिए अनुमतियाँ सेट करें। पासवर्ड एक बार माँगा जाएगा।
}

platform-drivers-refreshed-notice = { $os ->
    [windows] ड्राइवर की स्थिति रीफ़्रेश हो गई
   *[linux] अनुमतियों की स्थिति रीफ़्रेश हो गई
}

platform-custom-popup-desc = { $os ->
    [windows] Windows की डिफ़ॉल्ट सूचनाओं की जगह DSMaster का कंट्रोलर ओवरले दिखाता है
    [macos] कंट्रोलर की स्थिति की सूचनाएँ दिखाता है। सूचना की ध्वनि वैकल्पिक है।
   *[linux] सामान्य डेस्कटॉप सूचनाओं की जगह DSMaster का कंट्रोलर ओवरले दिखाता है
}

platform-driver-install-started = { $os ->
    [windows] { $name } का इंस्टॉलर डाउनलोड हो रहा है…
    [macos] सिस्टम सेटिंग्स खुल रही हैं…
   *[linux] डिवाइस अनुमतियों की तैयारी हो रही है…
}

platform-driver-install-running = { $os ->
    [windows] { $name } का इंस्टॉलर चल रहा है…
    [macos] सिस्टम सेटिंग्स में गोपनीयता और सुरक्षा खुल रही है…
   *[linux] आपके पासवर्ड की प्रतीक्षा है…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } इंस्टॉल हो गया। Xbox 360 और DS4 चालू करने के लिए DSMaster फिर से शुरू करें।
    [macos] सिस्टम सेटिंग्स खुल गई हैं। अनुमति दें और कहे जाने पर DSMaster फिर से शुरू करें।
   *[linux] अनुमतियाँ तैयार हैं। उन्हें लागू करने के लिए कंट्रोलर फिर से जोड़ें।
}

platform-driver-installed = { $os ->
    [windows] { $name } इंस्टॉल हो गया
    [macos] सिस्टम सेटिंग्स खुल गई हैं। अनुमति दें और कहे जाने पर DSMaster फिर से शुरू करें।
   *[linux] अनुमतियाँ तैयार हैं। उन्हें लागू करने के लिए कंट्रोलर फिर से जोड़ें।
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } का इंस्टॉलर बंद हो गया। फिर से जाँचें या कहे जाने पर कंप्यूटर रीस्टार्ट करें।
    [macos] सिस्टम सेटिंग्स खुल गई हैं। DSMaster को इनपुट मॉनिटरिंग और ऐक्सेसिबिलिटी की अनुमतियाँ दें।
   *[linux] सेटअप पूरा है, लेकिन ऐक्सेस अभी सक्रिय नहीं है। कंट्रोलर फिर से जोड़ें या लॉग आउट करके लॉग इन करें, फिर दोबारा जाँचें।
}

platform-driver-install-failed = { $os ->
    [windows] { $name } इंस्टॉल नहीं हो सका: { $err }
   *[linux] अनुमतियाँ सेट नहीं हो सकीं: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name } का आधिकारिक इंस्टॉलर डाउनलोड हो रहा है…
    [macos] सिस्टम सेटिंग्स खुल रही हैं…
   *[linux] अनुमतियाँ सेट करने की तैयारी हो रही है…
}

platform-driver-footer-running = { $os ->
    [windows] आगे बढ़ने के लिए { $name } की स्थापना पूरी करें
    [macos] सिस्टम सेटिंग्स → गोपनीयता और सुरक्षा में DSMaster को अनुमति दें
   *[linux] सेटअप पूरा करने के लिए माँगे जाने पर पासवर्ड डालें
}

action-select = चुनें…
notice-tray-unavailable-minimized = सिस्टम ट्रे नहीं मिली। विंडो मिनिमाइज़ कर दी गई।
notice-reset-to-default = डिफ़ॉल्ट मान बहाल हो गया
