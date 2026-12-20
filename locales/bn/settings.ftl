settings-title = সেটিংস

settings-tab-general = সাধারণ
settings-tab-drivers = { $os ->
    [windows] ড্রাইভার
   *[linux] অনুমতি
}
settings-tab-integrations = ইন্টিগ্রেশন
settings-tab-updates = আপডেট ও ডেটা

settings-language-title = ভাষা
settings-language-desc = DSMaster-এর ইন্টারফেসের ভাষা বেছে নিন
settings-language-system = সিস্টেমের ভাষা

enum-theme-dark = গাঢ়
enum-theme-light = হালকা
enum-theme-system = সিস্টেম অনুযায়ী

enum-appear-auto-white = স্বয়ংক্রিয় (সাদা)
enum-appear-auto-black = স্বয়ংক্রিয় (কালো)
enum-appear-ds-white = DS সাদা
enum-appear-ds-black = DS কালো
enum-appear-edge-white = Edge সাদা
enum-appear-edge-black = Edge কালো

settings-appearance-title = চেহারা
settings-appearance-subtitle = রঙের প্যালেট, হাইলাইটের রং, সিস্টেমের থিম এবং বিজ্ঞপ্তিতে কন্ট্রোলারের ছবি
settings-appearance-mode = চেহারার মোড
settings-appearance-mode-desc = গাঢ়, হালকা বা সিস্টেমের থিম বেছে নিন
settings-palette-title = রঙের প্যালেট
settings-palette-desc = প্রতিটি কার্ডে সংশ্লিষ্ট প্যালেটে DSMaster কেমন দেখায় তা দেখা যায়।
settings-accent-title = হাইলাইটের রং
settings-accent-default-tip = { $palette }-এর হাইলাইটের রং ({ $accent }) ব্যবহার করুন
settings-accent-lightbar = লাইট বার
settings-accent-lightbar-tip = সক্রিয় প্রোফাইলের লাইট বারের রং যথেষ্ট কনট্রাস্টসহ ব্যবহার করুন
settings-accent-desc-lightbar-active = কনট্রাস্ট সমন্বয় করে সক্রিয় প্রোফাইলের লাইট বারের রং ব্যবহার করা হচ্ছে
settings-accent-desc-lightbar-fallback = প্যালেটের ডিফল্ট রং ব্যবহার করা হচ্ছে। আলো বিভাগে স্থির বা প্রতিক্রিয়াশীল রং চালু করুন।
settings-accent-desc-default = সক্রিয় প্যালেটের হাইলাইটের রং ব্যবহার করা হচ্ছে
settings-accent-desc-custom = সুইচ, স্লাইডার, সক্রিয় ট্যাব এবং ফোকাসের সীমানায় প্রয়োগ হয়
settings-popup-art-title = বিজ্ঞপ্তিতে কন্ট্রোলারের ছবি
settings-popup-art-desc = DualSense বা Edge নিজে শনাক্ত করে। সাদা, কালো বা নির্দিষ্ট মডেলও বেছে নিতে পারেন।
settings-reduce-motion-title = অ্যানিমেশন কমান
settings-reduce-motion-desc = কন্ট্রোলের নড়াচড়া, কার্ডের পর্যায়ক্রমিক আবির্ভাব ও ইন্টারফেসের সূক্ষ্ম অ্যানিমেশন বন্ধ করে

settings-startup-title = চালু করা ও সিস্টেম ট্রে
settings-no-tray-title = সিস্টেম ট্রে পাওয়া যায়নি
settings-no-tray-body = উইন্ডো বন্ধ করলে DSMaster বন্ধ হয়ে যাবে।
settings-work-bg-title = ব্যাকগ্রাউন্ডে চালান
settings-work-bg-desc = উইন্ডো বন্ধ করলেও সিস্টেম ট্রেতে চলতে থাকে
settings-start-min-title = মিনিমাইজ করে চালু করুন
settings-start-min-desc = উইন্ডো না খুলে সিস্টেম ট্রেতে চালু হয়
settings-sep-batt-title = ব্যাটারির আলাদা আইকন
settings-hide-to-tray = সিস্টেম ট্রেতে লুকান

settings-drivers-recheck = আবার যাচাই করুন
settings-drivers-finishing = শেষ করা হচ্ছে…
settings-drivers-refreshing = { $name }-এর অবস্থা আপডেট হচ্ছে…
settings-drivers-installing-title = { $os ->
    [windows] ড্রাইভার ইনস্টল হচ্ছে
   *[linux] অনুমতি সেট করা হচ্ছে
}
settings-drivers-action-rec = পদক্ষেপ নেওয়ার পরামর্শ দেওয়া হচ্ছে
settings-drivers-not-supported = সমর্থিত নয়
settings-active-hw-title = সক্রিয় হার্ডওয়্যার
settings-active-hw-desc = USB বা ব্লুটুথ দিয়ে শনাক্ত কন্ট্রোলার
settings-active-hw-none = কোনো কন্ট্রোলার শনাক্ত হয়নি
settings-active-hw-multi = { $count }টি সংযুক্ত · { $model } ({ $transport })

settings-notif-title = বিজ্ঞপ্তি
settings-notif-test = পপআপ পরীক্ষা করুন
settings-notif-desktop-title = ডেস্কটপ বিজ্ঞপ্তি
settings-notif-desktop-desc = কন্ট্রোলার সংযুক্ত বা বিচ্ছিন্ন হলে বা চার্জ কমে গেলে বিজ্ঞপ্তি দেখায়
settings-notif-custom-title = কাস্টম পপআপ বিজ্ঞপ্তি
settings-notif-sound-title = কাস্টম বিজ্ঞপ্তির শব্দ
settings-notif-sound-desc = কন্ট্রোলারের বিজ্ঞপ্তি দেখা গেলে কাস্টম শব্দ বাজায়
settings-notif-vol-label = বিজ্ঞপ্তির শব্দের ভলিউম
settings-notif-size-title = কাস্টম পপআপের আকার
settings-notif-size-desc = বর্তমান স্কেল: { $scale }%
settings-notif-conn-title = সংযোগ ও বিচ্ছিন্নতার বিজ্ঞপ্তি
settings-notif-conn-desc = DualSense সংযুক্ত বা বিচ্ছিন্ন হলে জানান
settings-notif-low-title = কম চার্জের সতর্কতা
settings-notif-low-desc = চার্জ কম ব্যাটারির সীমায় পৌঁছালে সতর্ক করুন

settings-integrations-title = ইন্টিগ্রেশন (CemuHook ও DSX মড)
settings-dsu-title = CemuHook / DSU সার্ভার
settings-dsu-desc = এমুলেটরে (Cemu, Dolphin, Ryujinx, RPCS3) ক্যালিব্রেট করা জাইরো ও অ্যাক্সেলেরোমিটার ডেটা এবং টাচপ্যাড ডেটা পাঠায়
settings-dsu-listening = { $clients ->
    [one] 127.0.0.1:{ $port }-এ অপেক্ষা করছে · ১টি ক্লায়েন্ট
   *[other] 127.0.0.1:{ $port }-এ অপেক্ষা করছে · { $clients }টি ক্লায়েন্ট
}
settings-starting-on-port = { $port } পোর্টে চালু হচ্ছে
settings-dsx-title = DSX মডের UDP সার্ভার
settings-dsx-desc = DSX-এর UDP পোর্টে (6969) অপেক্ষা করে, যাতে গেম মড অ্যাডাপ্টিভ ট্রিগার ও এলইডি নিয়ন্ত্রণ করতে পারে
settings-dsx-state-active = মডের নিয়ন্ত্রণ সক্রিয়
settings-dsx-state-waiting = মডের জন্য অপেক্ষা করছে
settings-dsx-listening = 127.0.0.1:{ $port }-এ অপেক্ষা করছে · { $state } ({ $packets }টি প্যাকেট)
settings-dsx-reset-btn = মডের নিয়ন্ত্রণ রিসেট করুন
settings-dsx-reset-notice = DSX মডের নিয়ন্ত্রণ সরানো হয়েছে

settings-updates-title = আপডেট
settings-updates-checking = যাচাই করা হচ্ছে…
settings-updates-updating = আপডেট হচ্ছে…
settings-updates-check-now = এখনই যাচাই করুন
settings-updates-ready = DSMaster v{ $version } প্রস্তুত
settings-updates-verified = GitHub Releases-এর SHA-256 চেকসাম দিয়ে যাচাই করা হয়েছে।
settings-updates-auto-title = চালু হওয়ার সময় আপডেট যাচাই করুন
settings-updates-auto-desc = ব্যাকগ্রাউন্ডে GitHub Releases-এ DSMaster-এর নতুন সংস্করণ খুঁজুন
settings-updates-installed-title = ইনস্টল করা সংস্করণ
settings-updates-installed-desc = উৎস: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = কনফিগারেশন ও ডেটা
settings-config-subtitle = প্রোফাইল ও অ্যাপের পছন্দগুলি এই ডিভাইসে TOML ফরম্যাটে সংরক্ষিত হয়
settings-config-open-folder = কনফিগারেশন ফোল্ডার খুলুন
settings-config-open-failed = ফোল্ডার খোলা যায়নি: { $err }
settings-config-reload = ডিস্ক থেকে আবার লোড করুন
settings-config-reloaded = কনফিগারেশন আবার লোড হয়েছে
settings-config-reset = সব সেটিংস রিসেট করুন
settings-config-reset-done = ডিফল্ট সেটিংস ফিরিয়ে আনা হয়েছে

updater-available-notice = আপডেট পাওয়া গেছে: v{ $version }
updater-up-to-date = হালনাগাদ
updater-up-to-date-notice = DSMaster v{ $version } হালনাগাদ
updater-downloading = DSMaster v{ $version } ডাউনলোড হচ্ছে…
updater-verifying = v{ $version }-এর SHA-256 চেকসাম যাচাই হচ্ছে…
updater-extracting = DSMaster v{ $version } এক্সট্র্যাক্ট হচ্ছে…
updater-failed = আপডেট করা যায়নি: { $err }
updater-phase-downloading = ডাউনলোড হচ্ছে…
updater-phase-verifying = যাচাই হচ্ছে…
updater-phase-extracting = এক্সট্র্যাক্ট হচ্ছে…
updater-phase-restarting = আবার চালু হচ্ছে…
updater-phase-failed = ব্যর্থ

updater-checking-releases = GitHub Releases যাচাই হচ্ছে…
