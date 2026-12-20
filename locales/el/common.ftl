app-name = DSMaster

action-cancel = Ακύρωση
action-save = Αποθήκευση
action-close = Κλείσιμο
action-apply = Εφαρμογή
action-reset = Επαναφορά
action-delete = Διαγραφή
action-remove = Αφαίρεση
action-add = Προσθήκη
action-browse = Περιήγηση
action-open = Άνοιγμα
action-copy = Αντιγραφή
action-copied = Αντιγράφηκε
action-done = Τέλος
action-confirm = Επιβεβαίωση
action-enable = Ενεργοποίηση
action-disable = Απενεργοποίηση
action-refresh = Ανανέωση
action-retry = Δοκιμάστε ξανά
action-dismiss = Απόκρυψη
action-dismiss-esc = Απόκρυψη (Esc)
action-disconnect = Αποσύνδεση
action-later = Αργότερα
action-not-now = Όχι τώρα
action-import = Εισαγωγή

state-on = Ενεργό
state-off = Ανενεργό
state-enabled = Ενεργοποιημένο
state-disabled = Απενεργοποιημένο
state-auto = Αυτόματο
state-none = Κανένα
state-default = Προεπιλογή
state-active = Ενεργό
state-ready = Έτοιμο
state-idle = Σε αδράνεια
state-connected = Συνδεδεμένο
state-disconnected = Αποσυνδεδεμένο
state-unknown = Άγνωστο
state-charging = Φορτίζεται

emu-passthrough = Απευθείας σύνδεση
emu-off = Ανενεργή
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Ήχος Bluetooth
audio-route-bt-haptics = Απτική ανάδραση Bluetooth
audio-route-headset = Ακουστικά με μικρόφωνο
audio-route-usb = Ήχος USB
audio-route-idle = Σε αδράνεια

platform-vds-missing-notice = { $os ->
    [windows] Δεν βρέθηκε το usbip-win2. Εγκαταστήστε το vadimgrn/usbip-win2 για να χρησιμοποιήσετε εικονικό DualSense.
    [macos] Η εξομοίωση DualSense δεν είναι διαθέσιμη στο macOS. Χρησιμοποιήστε απευθείας σύνδεση.
   *[linux] Για εξομοίωση DualShock 4 ή DualSense, διαμορφώστε το Εικονικό DualSense στις Ρυθμίσεις → Δικαιώματα συστήματος.
}

platform-vigem-missing-notice = { $os ->
    [windows] Δεν βρέθηκε το ViGEmBus. Εγκαταστήστε το Nefarius ViGEmBus.
    [macos] Η εξομοίωση χειριστηρίου δεν είναι διαθέσιμη στο macOS. Χρησιμοποιήστε απευθείας σύνδεση.
   *[linux] Για εξομοίωση χειριστηρίου Xbox 360, διαμορφώστε τα Εικονικά χειριστήρια στις Ρυθμίσεις → Δικαιώματα συστήματος.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Εξομοίωση εικονικού DualSense USB μέσω usbip-win2
   *[linux] Εξομοίωση εικονικού DualSense
}

platform-vds-tooltip-missing = { $os ->
    [windows] Απαιτείται χειροκίνητη εγκατάσταση του προγράμματος οδήγησης usbip-win2 (vadimgrn/usbip-win2)
    [macos] Δεν διατίθεται στο macOS. Χρησιμοποιήστε απευθείας σύνδεση.
   *[linux] Ρυθμίστε τα δικαιώματα στις Ρυθμίσεις → Δικαιώματα συστήματος.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Το πρόγραμμα οδήγησης HidHide δεν έχει εγκατασταθεί
    [macos] Η απόκρυψη του φυσικού χειριστηρίου δεν υποστηρίζεται στο macOS
   *[linux] Για να κρύψετε το χειριστήριο, ρυθμίστε τα δικαιώματα στις Ρυθμίσεις → Δικαιώματα συστήματος.
}

platform-cloak-error-prefix = { $os ->
    [windows] Σφάλμα HidHide
   *[linux] Δεν ήταν δυνατή η απόκρυψη του χειριστηρίου
}

platform-cloak-tooltip-on = { $os ->
    [windows] Το φυσικό DualSense είναι κρυμμένο μέσω HidHide. Κάντε κλικ για εμφάνιση.
   *[linux] Το φυσικό DualSense είναι κρυμμένο από παιχνίδια και εφαρμογές. Κάντε κλικ για εμφάνιση.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Κρύψτε το φυσικό DualSense μέσω HidHide για να αποφύγετε τις διπλές εισόδους
    [macos] Η απόκρυψη του φυσικού DualSense δεν υποστηρίζεται στο macOS
   *[linux] Κρύψτε το φυσικό DualSense από τα παιχνίδια για να αποφύγετε τις διπλές εισόδους
}

platform-audio-device-card-title = { $os ->
    [windows] Συσκευή ήχου Windows (ηχείο και μικρόφωνο)
    [macos] Συσκευή ήχου συστήματος (CoreAudio)
   *[linux] Συσκευή ήχου συστήματος (PipeWire ή PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Το πρόγραμμα οδήγησης usbip-win2 απαιτείται για την καταχώριση εικονικών συσκευών ήχου στα Windows.
    [macos] Για εικονικές συσκευές ήχου στο macOS απαιτείται πρόσθετο CoreAudio HAL.
   *[linux] Απαιτούνται δικαιώματα συσκευής για να δημιουργηθούν οι συσκευές ήχου DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] Με σύνδεση USB, το μικρόφωνο του χειριστηρίου λειτουργεί ως κοινό μικρόφωνο USB. Επιλέξτε «DualSense Wireless Controller» ως είσοδο στις ρυθμίσεις ήχου των Windows ή στην εφαρμογή σας. Η ένδειξη παραπάνω δείχνει το επίπεδο του μικροφώνου Bluetooth.
    [macos] Για χρήση του μικροφώνου του χειριστηρίου μέσω USB, επιλέξτε «DualSense Wireless Controller» ως είσοδο στις Ρυθμίσεις συστήματος → Ήχος ή στην εφαρμογή σας.
   *[linux] Για χρήση του μικροφώνου του χειριστηρίου μέσω USB, επιλέξτε «DualSense Wireless Controller» ως είσοδο στις ρυθμίσεις ήχου ή στην εφαρμογή σας.
}

platform-open-driver-settings = { $os ->
    [windows] Άνοιγμα ρυθμίσεων προγραμμάτων οδήγησης
   *[linux] Άνοιγμα ρυθμίσεων δικαιωμάτων
}

platform-audio-cloak-warning = { $os ->
    [windows] Κρύψτε το φυσικό χειριστήριο με HidHide και ενεργοποιήστε ένα εικονικό για να χρησιμοποιήσετε το μικρόφωνο Bluetooth χωρίς ανεπιθύμητες εισόδους στο Steam.
    [macos] Συνδέστε το DualSense μέσω USB για να χρησιμοποιήσετε το μικρόφωνο απευθείας από τις ρυθμίσεις ήχου του macOS.
   *[linux] Κρύψτε το φυσικό χειριστήριο και ενεργοποιήστε ένα εικονικό για να χρησιμοποιήσετε το μικρόφωνο Bluetooth χωρίς διπλές εισόδους. Το Steam Input ενδέχεται να εξακολουθεί να εντοπίζει το φυσικό χειριστήριο.
}

platform-audio-speaker-desc = { $os ->
    [windows] Καταχωρίζει έξοδο ηχείου στις ρυθμίσεις ήχου των Windows
    [macos] Εικονική έξοδος ηχείου. Απαιτεί πρόσθετο CoreAudio HAL στο macOS.
   *[linux] Δημιουργεί έξοδο ηχείου DualSense στο PipeWire ή στο PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Καταχωρίζει είσοδο μικροφώνου στις ρυθμίσεις ήχου των Windows
    [macos] Εικονική είσοδος μικροφώνου. Απαιτεί πρόσθετο CoreAudio HAL στο macOS.
   *[linux] Δημιουργεί είσοδο μικροφώνου DualSense στο PipeWire ή στο PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Μικρόφωνο Windows
    [macos] Μικρόφωνο Mac
   *[linux] Μικρόφωνο συστήματος
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Το κουμπί μικροφώνου ελέγχει το μικρόφωνο των Windows
   *[linux] Το κουμπί μικροφώνου ελέγχει το μικρόφωνο του συστήματος
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Εναλλάσσει τη σίγαση του προεπιλεγμένου μικροφώνου Windows και συγχρονίζει την πορτοκαλί LED. Απενεργοποιεί την προσαρμοσμένη αντιστοίχιση του κουμπιού σίγασης.
    [macos] Εναλλάσσει τη σίγαση του προεπιλεγμένου μικροφώνου CoreAudio και συγχρονίζει την πορτοκαλί LED. Απενεργοποιεί την προσαρμοσμένη αντιστοίχιση του κουμπιού σίγασης.
   *[linux] Εναλλάσσει τη σίγαση του προεπιλεγμένου μικροφώνου PipeWire ή PulseAudio και συγχρονίζει την πορτοκαλί LED. Απενεργοποιεί την προσαρμοσμένη αντιστοίχιση του κουμπιού σίγασης.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Το κουμπί σίγασης ελέγχει το μικρόφωνο των Windows. Απενεργοποιήστε την παραπάνω επιλογή για να αλλάξετε την αντιστοίχιση ή τη συντόμευση.
   *[linux] Το κουμπί σίγασης ελέγχει το μικρόφωνο συστήματος. Απενεργοποιήστε την παραπάνω επιλογή για να αλλάξετε την αντιστοίχιση ή τη συντόμευση.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Πατήστε οποιοδήποτε πλήκτρο… (Esc για ακύρωση)
   *[linux] Πατήστε οποιοδήποτε πλήκτρο σε αυτό το παράθυρο… (Esc για ακύρωση)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Πατήστε το πλήκτρο του βήματος… (Esc για ακύρωση)
   *[linux] Πατήστε το πλήκτρο του βήματος σε αυτό το παράθυρο… (Esc για ακύρωση)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Δείχνει τη στάθμη της μπαταρίας σε ξεχωριστό εικονίδιο όσο το χειριστήριο είναι συνδεδεμένο. Καρφιτσώστε το μία φορά για να κρύβεται αυτόματα κατά την αποσύνδεση.
    [macos] Δείχνει τη στάθμη της μπαταρίας σε ξεχωριστό εικονίδιο στη γραμμή μενού όσο το χειριστήριο είναι συνδεδεμένο.
   *[linux] Δείχνει τη στάθμη της μπαταρίας σε ξεχωριστό εικονίδιο στην περιοχή ειδοποιήσεων όσο το χειριστήριο είναι συνδεδεμένο.
}

platform-run-at-startup-title = { $os ->
    [windows] Εκκίνηση με τα Windows
   *[linux] Εκκίνηση κατά τη σύνδεση
}

platform-run-at-startup-desc = { $os ->
    [windows] Αυτόματη εκκίνηση του DSMaster κατά τη σύνδεση στα Windows
    [macos] Αυτόματη εκκίνηση του DSMaster κατά τη σύνδεση στο macOS
   *[linux] Αυτόματη εκκίνηση του DSMaster κατά τη σύνδεση
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Σφάλμα μητρώου εκκίνησης
    [macos] Σφάλμα στοιχείου σύνδεσης
   *[linux] Σφάλμα αυτόματης εκκίνησης
}

platform-drivers-card-title = { $os ->
    [windows] Προγράμματα οδήγησης συστήματος
   *[linux] Δικαιώματα συστήματος
}

platform-settings-subtitle = { $os ->
    [windows] Εκκίνηση, ειδοποιήσεις, ενσωματώσεις, προγράμματα οδήγησης συστήματος και τοπική διαμόρφωση
   *[linux] Εκκίνηση, ειδοποιήσεις, ενσωματώσεις, δικαιώματα συστήματος και τοπική διαμόρφωση
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Προσβασιμότητα
   *[linux] Εικονικά χειριστήρια
}

platform-vigem-row-desc = { $os ->
    [windows] Εξομοιώνει χειριστήρια Xbox 360 και DualShock 4
    [macos] Απαιτείται για την αποστολή εντολών ποντικιού, πληκτρολογίου και πολυμέσων από το χειριστήριο
   *[linux] Επιτρέπει την εξομοίωση χειριστηρίου Xbox 360, ποντικιού και πληκτρολογίου
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Παρακολούθηση εισόδου
   *[linux] Πρόσβαση στο χειριστήριο
}

platform-hidhide-row-desc = { $os ->
    [windows] Κρύβει το φυσικό DualSense για αποφυγή διπλών εισόδων
    [macos] Απαιτείται για την ανάγνωση δεδομένων DualSense μέσω USB και Bluetooth
   *[linux] Επιτρέπει στο DSMaster να διαβάζει το DualSense και να το κρύβει από τα παιχνίδια
}

platform-hidhide-row-desc-arm64 = Κρύβει το φυσικό DualSense για να αποφεύγονται οι διπλές είσοδοι · Χειροκίνητη εγκατάσταση σε ARM64 (ανοίγει τον οδηγό)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Εικονικά χειριστήρια και απόκρυψη
   *[linux] Εικονικό DualSense
}

platform-vds-row-desc = { $os ->
    [windows] Εικονικός κεντρικός υπολογιστής USB για εξομοίωση DualSense · Με αυστηρό σύστημα κατά της εξαπάτησης, χρησιμοποιήστε απευθείας σύνδεση
    [macos] Η εξομοίωση Xbox 360, DS4 και DualSense και η απόκρυψη δεν υποστηρίζονται στο macOS. Χρησιμοποιήστε απευθείας σύνδεση.
   *[linux] Επιτρέπει την εξομοίωση DualShock 4 ή DualSense · Με αυστηρό σύστημα κατά της εξαπάτησης, χρησιμοποιήστε απευθείας σύνδεση
}

platform-driver-install-button = { $os ->
    [windows] Εγκατάσταση
    [macos] Άνοιγμα Ρυθμίσεων συστήματος
   *[linux] Ρύθμιση δικαιωμάτων
}

platform-driver-status-ok = { $os ->
    [windows] Εγκατεστημένο
    [macos] Χορηγήθηκε
   *[linux] Έτοιμο
}

platform-driver-status-missing = { $os ->
    [windows] Λείπει
    [macos] Δεν χορηγήθηκε
   *[linux] Χωρίς πρόσβαση
}

platform-driver-phase-downloading = { $os ->
    [windows] Λήψη…
    [macos] Άνοιγμα…
   *[linux] Προετοιμασία…
}

platform-driver-phase-running = { $os ->
    [windows] Εγκατάσταση…
    [macos] Άνοιγμα…
   *[linux] Εξουσιοδότηση…
}

platform-drivers-missing-hint = { $os ->
    [windows] Πατήστε Εγκατάσταση δίπλα στο πρόγραμμα οδήγησης που λείπει για να ανοίξει το επίσημο πρόγραμμα εγκατάστασης
    [macos] Ανοίξτε τις Ρυθμίσεις συστήματος και δώστε στο DSMaster δικαιώματα Παρακολούθησης εισόδου και Προσβασιμότητας
   *[linux] Ρυθμίστε τα δικαιώματα για να δώσετε στο DSMaster πρόσβαση στο χειριστήριο. Ο κωδικός θα ζητηθεί μία φορά.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Η κατάσταση των προγραμμάτων οδήγησης ανανεώθηκε
   *[linux] Η κατάσταση των δικαιωμάτων ανανεώθηκε
}

platform-custom-popup-desc = { $os ->
    [windows] Εμφανίζει αναδυόμενη ειδοποίηση του DSMaster αντί των προεπιλεγμένων ειδοποιήσεων των Windows
    [macos] Εμφανίζει ειδοποιήσεις για το χειριστήριο με προαιρετικό ήχο
   *[linux] Εμφανίζει ειδοποίηση του DSMaster αντί των τυπικών ειδοποιήσεων επιφάνειας εργασίας
}

platform-driver-install-started = { $os ->
    [windows] Λήψη προγράμματος εγκατάστασης για { $name }…
    [macos] Άνοιγμα Ρυθμίσεων συστήματος…
   *[linux] Προετοιμασία δικαιωμάτων συσκευής…
}

platform-driver-install-running = { $os ->
    [windows] Εκτέλεση προγράμματος εγκατάστασης για { $name }…
    [macos] Άνοιγμα Απορρήτου και ασφάλειας στις Ρυθμίσεις συστήματος…
   *[linux] Αναμονή για τον κωδικό πρόσβασής σας…
}

platform-driver-installed-restart = { $os ->
    [windows] Το { $name } εγκαταστάθηκε. Επανεκκινήστε το DSMaster για να ενεργοποιήσετε Xbox 360 και DS4.
    [macos] Άνοιξαν οι Ρυθμίσεις συστήματος. Χορηγήστε το δικαίωμα και επανεκκινήστε το DSMaster αν σας ζητηθεί.
   *[linux] Τα δικαιώματα είναι έτοιμα. Συνδέστε ξανά το χειριστήριο για να εφαρμοστούν.
}

platform-driver-installed = { $os ->
    [windows] Το { $name } εγκαταστάθηκε
    [macos] Άνοιξαν οι Ρυθμίσεις συστήματος. Χορηγήστε το δικαίωμα και επανεκκινήστε το DSMaster αν σας ζητηθεί.
   *[linux] Τα δικαιώματα είναι έτοιμα. Συνδέστε ξανά το χειριστήριο για να εφαρμοστούν.
}

platform-driver-install-incomplete = { $os ->
    [windows] Το πρόγραμμα εγκατάστασης για { $name } έκλεισε. Ελέγξτε ξανά ή κάντε επανεκκίνηση αν σας ζητηθεί.
    [macos] Άνοιξαν οι Ρυθμίσεις συστήματος. Δώστε στο DSMaster δικαιώματα Παρακολούθησης εισόδου και Προσβασιμότητας.
   *[linux] Η ρύθμιση ολοκληρώθηκε, αλλά η πρόσβαση δεν ενεργοποιήθηκε ακόμη. Συνδέστε ξανά το χειριστήριο ή συνδεθείτε πάλι στον λογαριασμό σας και ελέγξτε ξανά.
}

platform-driver-install-failed = { $os ->
    [windows] Αποτυχία εγκατάστασης του { $name }: { $err }
   *[linux] Αποτυχία ρύθμισης δικαιωμάτων: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Λήψη του επίσημου προγράμματος εγκατάστασης για { $name }…
    [macos] Άνοιγμα Ρυθμίσεων συστήματος…
   *[linux] Προετοιμασία ρύθμισης δικαιωμάτων…
}

platform-driver-footer-running = { $os ->
    [windows] Ολοκληρώστε την εγκατάσταση του { $name } για να συνεχίσετε
    [macos] Ενεργοποιήστε το DSMaster στις Ρυθμίσεις συστήματος → Απόρρητο και ασφάλεια
   *[linux] Πληκτρολογήστε τον κωδικό πρόσβασης όταν σας ζητηθεί για να ολοκληρώσετε τη ρύθμιση
}

action-select = Επιλογή…
notice-tray-unavailable-minimized = Δεν βρέθηκε περιοχή ειδοποιήσεων. Το παράθυρο ελαχιστοποιήθηκε.
notice-reset-to-default = Επαναφέρθηκε η προεπιλογή
