app-name = DSMaster

action-cancel = বাতিল করুন
action-save = সংরক্ষণ করুন
action-close = বন্ধ করুন
action-apply = প্রয়োগ করুন
action-reset = রিসেট করুন
action-delete = মুছুন
action-remove = সরান
action-add = যোগ করুন
action-browse = ব্রাউজ করুন
action-open = খুলুন
action-copy = কপি করুন
action-copied = কপি হয়েছে
action-done = সম্পন্ন
action-confirm = নিশ্চিত করুন
action-enable = সক্রিয় করুন
action-disable = নিষ্ক্রিয় করুন
action-refresh = রিফ্রেশ করুন
action-retry = আবার চেষ্টা করুন
action-dismiss = বার্তা বন্ধ করুন
action-dismiss-esc = বার্তা বন্ধ করুন (Esc)
action-disconnect = সংযোগ বিচ্ছিন্ন করুন
action-later = পরে
action-not-now = এখন নয়
action-import = আমদানি করুন

state-on = চালু
state-off = বন্ধ
state-enabled = সক্রিয়
state-disabled = নিষ্ক্রিয়
state-auto = স্বয়ংক্রিয়
state-none = কিছুই নেই
state-default = ডিফল্ট
state-active = সক্রিয়
state-ready = প্রস্তুত
state-idle = নিষ্ক্রিয়
state-connected = সংযুক্ত
state-disconnected = বিচ্ছিন্ন
state-unknown = অজানা
state-charging = চার্জ হচ্ছে

emu-passthrough = সরাসরি সংযোগ
emu-off = বন্ধ
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = ব্লুটুথ অডিও
audio-route-bt-haptics = ব্লুটুথ হ্যাপটিক্স
audio-route-headset = হেডসেট
audio-route-usb = USB অডিও
audio-route-idle = নিষ্ক্রিয়

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 পাওয়া যায়নি। ভার্চুয়াল DualSense ব্যবহার করতে vadimgrn/usbip-win2 ইনস্টল করুন।
    [macos] macOS-এ ভার্চুয়াল DualSense এমুলেশন নেই। সরাসরি সংযোগ ব্যবহার করুন।
   *[linux] DualShock 4 বা DualSense এমুলেট করতে সেটিংস → সিস্টেমের অনুমতি থেকে ভার্চুয়াল DualSense সেট করুন।
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus পাওয়া যায়নি। Nefarius ViGEmBus ইনস্টল করুন।
    [macos] macOS-এ ভার্চুয়াল কন্ট্রোলার এমুলেশন নেই। সরাসরি সংযোগ ব্যবহার করুন।
   *[linux] Xbox 360 কন্ট্রোলার এমুলেট করতে সেটিংস → সিস্টেমের অনুমতি থেকে ভার্চুয়াল কন্ট্রোলার সেট করুন।
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2 দিয়ে ভার্চুয়াল USB DualSense এমুলেট করুন
   *[linux] ভার্চুয়াল DualSense এমুলেট করুন
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 ড্রাইভার (vadimgrn/usbip-win2) নিজে ইনস্টল করতে হবে
    [macos] macOS-এ পাওয়া যায় না। সরাসরি সংযোগ ব্যবহার করুন।
   *[linux] সেটিংস → সিস্টেমের অনুমতিতে গিয়ে অনুমতি সেট করুন।
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide ড্রাইভার ইনস্টল করা নেই
    [macos] macOS-এ আসল কন্ট্রোলার লুকানো যায় না
   *[linux] কন্ট্রোলার লুকাতে সেটিংস → সিস্টেমের অনুমতি থেকে অনুমতি সেট করুন।
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide ত্রুটি
   *[linux] কন্ট্রোলার লুকানো যায়নি
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide দিয়ে আসল DualSense লুকানো হয়েছে। আবার দেখাতে ক্লিক করুন।
   *[linux] গেম ও অ্যাপ থেকে আসল DualSense লুকানো হয়েছে। আবার দেখাতে ক্লিক করুন।
}

platform-cloak-tooltip-off = { $os ->
    [windows] একই ইনপুট দুবার যাওয়া ঠেকাতে HidHide দিয়ে আসল DualSense লুকান
    [macos] macOS-এ আসল DualSense লুকানো যায় না
   *[linux] একই ইনপুট দুবার যাওয়া ঠেকাতে গেম থেকে আসল DualSense লুকান
}

platform-audio-device-card-title = { $os ->
    [windows] Windows অডিও ডিভাইস (স্পিকার ও মাইক)
    [macos] সিস্টেম অডিও ডিভাইস (CoreAudio)
   *[linux] সিস্টেম অডিও ডিভাইস (PipeWire বা PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Windows-এ ভার্চুয়াল অডিও ডিভাইস নিবন্ধনের জন্য usbip-win2 ড্রাইভার প্রয়োজন।
    [macos] macOS-এ ভার্চুয়াল সিস্টেম অডিও ডিভাইসের জন্য CoreAudio HAL প্লাগ-ইন প্রয়োজন।
   *[linux] DualSense অডিও ডিভাইস তৈরি করতে ডিভাইস ব্যবহারের অনুমতি প্রয়োজন।
}

platform-usb-mic-note = { $os ->
    [windows] USB দিয়ে সংযুক্ত হলে কন্ট্রোলারের মাইক সাধারণ USB মাইকের মতো কাজ করে। Windows-এর সাউন্ড সেটিংস বা অ্যাপে ইনপুট হিসেবে “DualSense Wireless Controller” বেছে নিন। উপরের মিটারটি ব্লুটুথ মাইকের মাত্রা দেখায়।
    [macos] USB দিয়ে কন্ট্রোলারের মাইক ব্যবহার করতে সিস্টেম সেটিংস → সাউন্ড বা আপনার অ্যাপে ইনপুট হিসেবে “DualSense Wireless Controller” বেছে নিন।
   *[linux] USB দিয়ে কন্ট্রোলারের মাইক ব্যবহার করতে সাউন্ড সেটিংস বা আপনার অ্যাপে ইনপুট হিসেবে “DualSense Wireless Controller” বেছে নিন।
}

platform-open-driver-settings = { $os ->
    [windows] ড্রাইভার সেটিংস খুলুন
   *[linux] অনুমতির সেটিংস খুলুন
}

platform-audio-cloak-warning = { $os ->
    [windows] ব্লুটুথ মাইক ব্যবহারকালে Steam-এ অনাকাঙ্ক্ষিত ইনপুট ঠেকাতে HidHide দিয়ে আসল কন্ট্রোলার লুকিয়ে একটি ভার্চুয়াল কন্ট্রোলার চালু করুন।
    [macos] macOS-এর সাউন্ড সেটিংসে সরাসরি DualSense মাইক ব্যবহার করতে USB দিয়ে সংযুক্ত করুন।
   *[linux] গেমে একই ইনপুট দুবার না পাঠিয়ে ব্লুটুথ মাইক ব্যবহার করতে আসল কন্ট্রোলার লুকিয়ে একটি ভার্চুয়াল কন্ট্রোলার চালু করুন। Steam Input এখনো কন্ট্রোলারটি দেখতে পারে।
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows-এর সাউন্ড সেটিংসে স্পিকার আউটপুট নিবন্ধন করে
    [macos] ভার্চুয়াল স্পিকার আউটপুট। macOS-এ CoreAudio HAL প্লাগ-ইন প্রয়োজন।
   *[linux] PipeWire বা PulseAudio-তে DualSense স্পিকার আউটপুট তৈরি করে
}

platform-audio-mic-desc = { $os ->
    [windows] Windows-এর সাউন্ড সেটিংসে মাইক্রোফোন ইনপুট নিবন্ধন করে
    [macos] ভার্চুয়াল মাইক্রোফোন ইনপুট। macOS-এ CoreAudio HAL প্লাগ-ইন প্রয়োজন।
   *[linux] PipeWire বা PulseAudio-তে DualSense মাইক্রোফোন ইনপুট তৈরি করে
}

platform-sys-mic-badge = { $os ->
    [windows] Windows মাইক
    [macos] Mac মাইক
   *[linux] সিস্টেমের মাইক
}

platform-sys-mic-toggle-title = { $os ->
    [windows] মাইক বোতাম Windows-এর মাইক নিয়ন্ত্রণ করে
   *[linux] মাইক বোতাম সিস্টেমের মাইক নিয়ন্ত্রণ করে
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows-এর ডিফল্ট মাইক মিউট বা আনমিউট করে এবং কমলা LED সিঙ্ক করে। মিউট বোতামের কাস্টম ম্যাপিং বন্ধ হয়ে যায়।
    [macos] ডিফল্ট CoreAudio মাইক মিউট বা আনমিউট করে এবং কমলা LED সিঙ্ক করে। মিউট বোতামের কাস্টম ম্যাপিং বন্ধ হয়ে যায়।
   *[linux] ডিফল্ট PipeWire বা PulseAudio মাইক মিউট বা আনমিউট করে এবং কমলা LED সিঙ্ক করে। মিউট বোতামের কাস্টম ম্যাপিং বন্ধ হয়ে যায়।
}

platform-sys-mic-locked-info = { $os ->
    [windows] মিউট বোতাম Windows-এর মাইক নিয়ন্ত্রণ করছে। ম্যাপিং বা শর্টকাট বদলাতে উপরের বিকল্পটি বন্ধ করুন।
   *[linux] মিউট বোতাম সিস্টেমের মাইক নিয়ন্ত্রণ করছে। ম্যাপিং বা শর্টকাট বদলাতে উপরের বিকল্পটি বন্ধ করুন।
}

platform-hotkey-record-prompt = { $os ->
    [windows] যেকোনো কি চাপুন… (বাতিল করতে Esc)
   *[linux] এই উইন্ডোতে যেকোনো কি চাপুন… (বাতিল করতে Esc)
}

platform-macro-step-record-prompt = { $os ->
    [windows] এই ধাপের কি চাপুন… (বাতিল করতে Esc)
   *[linux] এই উইন্ডোতে এই ধাপের কি চাপুন… (বাতিল করতে Esc)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] কন্ট্রোলার সংযুক্ত থাকা অবস্থায় আলাদা ট্রে আইকনে ব্যাটারির চার্জ দেখায়। সংযোগ বিচ্ছিন্ন হলে স্বয়ংক্রিয়ভাবে লুকাতে আইকনটি একবার পিন করুন।
    [macos] কন্ট্রোলার সংযুক্ত থাকা অবস্থায় মেনু বারে আলাদা আইকনে ব্যাটারির চার্জ দেখায়।
   *[linux] কন্ট্রোলার সংযুক্ত থাকা অবস্থায় আলাদা ট্রে আইকনে ব্যাটারির চার্জ দেখায়।
}

platform-run-at-startup-title = { $os ->
    [windows] Windows-এর সঙ্গে চালু করুন
   *[linux] লগ ইন করলে চালু করুন
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows-এ সাইন ইন করলে DSMaster স্বয়ংক্রিয়ভাবে চালু হয়
    [macos] macOS-এ লগ ইন করলে DSMaster স্বয়ংক্রিয়ভাবে চালু হয়
   *[linux] লগ ইন করলে DSMaster স্বয়ংক্রিয়ভাবে চালু হয়
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] স্টার্টআপ রেজিস্ট্রি ত্রুটি
    [macos] লগইন আইটেম ত্রুটি
   *[linux] স্বয়ংক্রিয়ভাবে চালু করার ত্রুটি
}

platform-drivers-card-title = { $os ->
    [windows] সিস্টেম ড্রাইভার
   *[linux] সিস্টেমের অনুমতি
}

platform-settings-subtitle = { $os ->
    [windows] অ্যাপ চালু করা, বিজ্ঞপ্তি, ইন্টিগ্রেশন, সিস্টেম ড্রাইভার ও স্থানীয় কনফিগারেশন
   *[linux] অ্যাপ চালু করা, বিজ্ঞপ্তি, ইন্টিগ্রেশন, সিস্টেমের অনুমতি ও স্থানীয় কনফিগারেশন
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] অ্যাক্সেসিবিলিটি
   *[linux] ভার্চুয়াল কন্ট্রোলার
}

platform-vigem-row-desc = { $os ->
    [windows] ভার্চুয়াল Xbox 360 ও DualShock 4 কন্ট্রোলার অনুকরণ করে
    [macos] কন্ট্রোলার থেকে মাউস, কিবোর্ড ও মিডিয়া কির ইনপুট পাঠাতে প্রয়োজন
   *[linux] Xbox 360 কন্ট্রোলার, মাউস ও কিবোর্ড অনুকরণ করতে দেয়
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] ইনপুট মনিটরিং
   *[linux] কন্ট্রোলার ব্যবহারের অনুমতি
}

platform-hidhide-row-desc = { $os ->
    [windows] একই ইনপুট দুবার যাওয়া ঠেকাতে আসল DualSense লুকায়
    [macos] USB ও ব্লুটুথ দিয়ে DualSense-এর ইনপুট পড়তে প্রয়োজন
   *[linux] DSMaster-কে DualSense-এর ইনপুট পড়তে ও গেম থেকে কন্ট্রোলারটি লুকাতে দেয়, যাতে একই ইনপুট দুবার না যায়
}

platform-hidhide-row-desc-arm64 = একই ইনপুট দুবার যাওয়া ঠেকাতে আসল DualSense লুকায় · ARM64-এ ম্যানুয়াল ইনস্টলেশন (নির্দেশিকা খোলে)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] ভার্চুয়াল কন্ট্রোলার ও কন্ট্রোলার লুকানো
   *[linux] ভার্চুয়াল DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense এমুলেশনের ভার্চুয়াল USB হোস্ট। কড়া অ্যান্টি-চিট আছে এমন গেমে সরাসরি সংযোগ ব্যবহার করুন।
    [macos] macOS-এ Xbox 360, DS4 বা DualSense এমুলেশন এবং কন্ট্রোলার লুকানোর সুবিধা নেই। সরাসরি সংযোগ ব্যবহার করুন।
   *[linux] DualShock 4 বা DualSense এমুলেশন করতে দেয়। কড়া অ্যান্টি-চিট আছে এমন গেমে সরাসরি সংযোগ ব্যবহার করুন।
}

platform-driver-install-button = { $os ->
    [windows] ইনস্টল করুন
    [macos] সিস্টেম সেটিংস খুলুন
   *[linux] অনুমতি সেট করুন
}

platform-driver-status-ok = { $os ->
    [windows] ইনস্টল করা হয়েছে
    [macos] অনুমতি দেওয়া হয়েছে
   *[linux] প্রস্তুত
}

platform-driver-status-missing = { $os ->
    [windows] ইনস্টল করা হয়নি
    [macos] অনুমতি দেওয়া হয়নি
   *[linux] ব্যবহারের অনুমতি নেই
}

platform-driver-phase-downloading = { $os ->
    [windows] ডাউনলোড হচ্ছে…
    [macos] খোলা হচ্ছে…
   *[linux] প্রস্তুত করা হচ্ছে…
}

platform-driver-phase-running = { $os ->
    [windows] ইনস্টল হচ্ছে…
    [macos] খোলা হচ্ছে…
   *[linux] অনুমোদন করা হচ্ছে…
}

platform-drivers-missing-hint = { $os ->
    [windows] অফিশিয়াল ইনস্টলার চালাতে অনুপস্থিত ড্রাইভারের পাশে «ইনস্টল করুন» ক্লিক করুন
    [macos] সিস্টেম সেটিংস খুলে DSMaster-কে ইনপুট মনিটরিং ও অ্যাক্সেসিবিলিটির অনুমতি দিন
   *[linux] DSMaster-কে কন্ট্রোলার ব্যবহারের অনুমতি দিন। একবার পাসওয়ার্ড চাওয়া হবে।
}

platform-drivers-refreshed-notice = { $os ->
    [windows] ড্রাইভারের অবস্থা আপডেট হয়েছে
   *[linux] অনুমতির অবস্থা আপডেট হয়েছে
}

platform-custom-popup-desc = { $os ->
    [windows] Windows-এর ডিফল্ট বিজ্ঞপ্তির বদলে DSMaster-এর পপআপ দেখায়
    [macos] কন্ট্রোলারের অবস্থা জানায়। চাইলে বিজ্ঞপ্তির শব্দ চালু করা যায়।
   *[linux] সাধারণ ডেস্কটপ বিজ্ঞপ্তির বদলে DSMaster-এর পপআপ দেখায়
}

platform-driver-install-started = { $os ->
    [windows] { $name } ইনস্টলার ডাউনলোড হচ্ছে…
    [macos] সিস্টেম সেটিংস খোলা হচ্ছে…
   *[linux] ডিভাইসের অনুমতি সেট করার প্রস্তুতি চলছে…
}

platform-driver-install-running = { $os ->
    [windows] { $name } ইনস্টলার চালানো হচ্ছে…
    [macos] সিস্টেম সেটিংসে গোপনীয়তা ও নিরাপত্তা খোলা হচ্ছে…
   *[linux] পাসওয়ার্ডের জন্য অপেক্ষা করছে…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } ইনস্টল হয়েছে। Xbox 360 ও DS4 চালু করতে DSMaster আবার চালু করুন।
    [macos] সিস্টেম সেটিংস খুলেছে। অনুমতি দিন এবং বলা হলে DSMaster আবার চালু করুন।
   *[linux] অনুমতি প্রস্তুত। তা প্রয়োগ করতে কন্ট্রোলার আবার সংযুক্ত করুন।
}

platform-driver-installed = { $os ->
    [windows] { $name } ইনস্টল হয়েছে
    [macos] সিস্টেম সেটিংস খুলেছে। অনুমতি দিন এবং বলা হলে DSMaster আবার চালু করুন।
   *[linux] অনুমতি প্রস্তুত। তা প্রয়োগ করতে কন্ট্রোলার আবার সংযুক্ত করুন।
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } ইনস্টলার বন্ধ হয়েছে। আবার যাচাই করুন অথবা বলা হলে কম্পিউটার পুনরায় চালু করুন।
    [macos] সিস্টেম সেটিংস খুলেছে। DSMaster-কে ইনপুট মনিটরিং ও অ্যাক্সেসিবিলিটির অনুমতি দিন।
   *[linux] সেটআপ শেষ হলেও এখনো অ্যাক্সেস চালু হয়নি। কন্ট্রোলার আবার সংযুক্ত করুন বা আবার লগ ইন করে অনুমতি যাচাই করুন।
}

platform-driver-install-failed = { $os ->
    [windows] { $name } ইনস্টল হয়নি: { $err }
   *[linux] অনুমতি সেট করা যায়নি: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name }-এর অফিশিয়াল ইনস্টলার ডাউনলোড হচ্ছে…
    [macos] সিস্টেম সেটিংস খোলা হচ্ছে…
   *[linux] অনুমতি সেট করার প্রস্তুতি চলছে…
}

platform-driver-footer-running = { $os ->
    [windows] চালিয়ে যেতে { $name } ইনস্টল করা শেষ করুন
    [macos] সিস্টেম সেটিংস → গোপনীয়তা ও নিরাপত্তায় DSMaster চালু করুন
   *[linux] সেটআপ শেষ করতে অনুরোধ এলে পাসওয়ার্ড দিন
}

action-select = বেছে নিন…
notice-tray-unavailable-minimized = সিস্টেম ট্রে পাওয়া যায়নি। উইন্ডো মিনিমাইজ করা হয়েছে।
notice-reset-to-default = ডিফল্ট মান ফিরিয়ে আনা হয়েছে
