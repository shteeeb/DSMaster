app-name = DSMaster

action-cancel = Annulla
action-save = Salva
action-close = Chiudi
action-apply = Applica
action-reset = Ripristina
action-delete = Elimina
action-remove = Rimuovi
action-add = Aggiungi
action-browse = Sfoglia
action-open = Apri
action-copy = Copia
action-copied = Copiato
action-done = Fatto
action-confirm = Conferma
action-enable = Attiva
action-disable = Disattiva
action-refresh = Aggiorna
action-retry = Riprova
action-dismiss = Ignora
action-dismiss-esc = Ignora (Esc)
action-disconnect = Disconnetti
action-later = Più tardi
action-not-now = Non ora
action-import = Importa

state-on = Attivo
state-off = Disattivo
state-enabled = Attivato
state-disabled = Disattivato
state-auto = Automatico
state-none = Nessuno
state-default = Predefinito
state-active = Attivo
state-ready = Pronto
state-idle = Inattivo
state-connected = Connesso
state-disconnected = Disconnesso
state-unknown = Sconosciuto
state-charging = In carica

emu-passthrough = Connessione diretta
emu-off = Disattivata
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Audio Bluetooth
audio-route-bt-haptics = Aptica Bluetooth
audio-route-headset = Cuffie con microfono
audio-route-usb = Audio USB
audio-route-idle = Inattivo

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 non rilevato. Installa vadimgrn/usbip-win2 per usare il DualSense virtuale.
    [macos] L’emulazione DualSense non è disponibile su macOS. Usa la connessione diretta.
   *[linux] Per emulare un DualShock 4 o un DualSense, configura DualSense virtuale in Impostazioni → Autorizzazioni di sistema.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus non rilevato. Installa Nefarius ViGEmBus.
    [macos] L’emulazione dei controller non è disponibile su macOS. Usa la connessione diretta.
   *[linux] Per emulare un controller Xbox 360, configura Controller virtuali in Impostazioni → Autorizzazioni di sistema.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Emula un DualSense USB virtuale tramite usbip-win2
   *[linux] Emula un DualSense virtuale
}

platform-vds-tooltip-missing = { $os ->
    [windows] Richiede l’installazione del driver usbip-win2 (vadimgrn/usbip-win2)
    [macos] Non disponibile su macOS. Usa la connessione diretta.
   *[linux] Configura le autorizzazioni in Impostazioni → Autorizzazioni di sistema.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Il driver HidHide non è installato
    [macos] macOS non supporta l’occultamento del controller fisico
   *[linux] Per nascondere il controller, configura le autorizzazioni in Impostazioni → Autorizzazioni di sistema.
}

platform-cloak-error-prefix = { $os ->
    [windows] Errore di HidHide
   *[linux] Impossibile nascondere il controller
}

platform-cloak-tooltip-on = { $os ->
    [windows] Il DualSense fisico è nascosto tramite HidHide. Fai clic per renderlo visibile.
   *[linux] Il DualSense fisico è nascosto a giochi e app. Fai clic per renderlo visibile.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Nascondi il DualSense fisico tramite HidHide per evitare input doppi
    [macos] macOS non supporta l’occultamento del DualSense fisico
   *[linux] Nascondi il DualSense fisico ai giochi per evitare input doppi
}

platform-audio-device-card-title = { $os ->
    [windows] Dispositivo audio Windows (altoparlante e microfono)
    [macos] Dispositivo audio di sistema (CoreAudio)
   *[linux] Dispositivo audio di sistema (PipeWire o PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Per registrare dispositivi audio virtuali in Windows è necessario il driver usbip-win2.
    [macos] macOS richiede un plugin HAL CoreAudio per creare dispositivi audio virtuali.
   *[linux] Per creare i dispositivi audio DualSense sono necessarie le autorizzazioni del dispositivo.
}

platform-usb-mic-note = { $os ->
    [windows] Con un collegamento USB, il microfono del controller funziona come un normale microfono USB. Seleziona «DualSense Wireless Controller» come ingresso nelle impostazioni audio di Windows o nell’app. L’indicatore sopra misura il microfono Bluetooth.
    [macos] Per usare il microfono del controller via USB, seleziona «DualSense Wireless Controller» come ingresso in Impostazioni di Sistema → Suono o nell’app.
   *[linux] Per usare il microfono del controller via USB, seleziona «DualSense Wireless Controller» come ingresso nelle impostazioni audio o nell’app.
}

platform-open-driver-settings = { $os ->
    [windows] Apri impostazioni dei driver
   *[linux] Apri impostazioni delle autorizzazioni
}

platform-audio-cloak-warning = { $os ->
    [windows] Attiva HidHide con un controller virtuale per usare il microfono Bluetooth senza provocare input indesiderati in Steam.
    [macos] Collega il DualSense via USB per usare il microfono direttamente nelle impostazioni audio di macOS.
   *[linux] Nascondi il controller fisico e attiva un controller virtuale per usare il microfono Bluetooth senza input doppi nei giochi. Steam Input potrebbe ancora vedere il controller.
}

platform-audio-speaker-desc = { $os ->
    [windows] Registra un’uscita Altoparlanti nelle impostazioni audio di Windows
    [macos] Uscita altoparlante virtuale. Su macOS richiede un plugin HAL CoreAudio.
   *[linux] Crea un’uscita altoparlante DualSense in PipeWire o PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Registra un ingresso Microfono nelle impostazioni audio di Windows
    [macos] Ingresso microfono virtuale. Su macOS richiede un plugin HAL CoreAudio.
   *[linux] Crea un ingresso microfono DualSense in PipeWire o PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Microfono Windows
    [macos] Microfono Mac
   *[linux] Microfono di sistema
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Il pulsante microfono controlla il microfono di Windows
   *[linux] Il pulsante microfono controlla il microfono di sistema
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Disattiva o riattiva il microfono predefinito di Windows e sincronizza il LED arancione. Disabilita la rimappatura personalizzata del pulsante Muto.
    [macos] Disattiva o riattiva il microfono CoreAudio predefinito e sincronizza il LED arancione. Disabilita la rimappatura personalizzata del pulsante Muto.
   *[linux] Disattiva o riattiva il microfono predefinito di PipeWire o PulseAudio e sincronizza il LED arancione. Disabilita la rimappatura personalizzata del pulsante Muto.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Il pulsante Muto controlla il microfono di Windows. Disattiva l’opzione qui sopra per cambiare la rimappatura o il tasto di scelta rapida.
   *[linux] Il pulsante Muto controlla il microfono di sistema. Disattiva l’opzione qui sopra per cambiare la rimappatura o il tasto di scelta rapida.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Premi un tasto qualsiasi… (Esc per annullare)
   *[linux] Premi un tasto qualsiasi in questa finestra… (Esc per annullare)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Premi il tasto del passaggio… (Esc per annullare)
   *[linux] Premi il tasto del passaggio in questa finestra… (Esc per annullare)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Mostra la carica in un’icona separata mentre un controller è connesso. Fissa l’icona una volta per nasconderla automaticamente alla disconnessione.
    [macos] Mostra la carica in un’icona separata nella barra dei menu mentre un controller è connesso.
   *[linux] Mostra la carica in un’icona separata nell’area di notifica mentre un controller è connesso.
}

platform-run-at-startup-title = { $os ->
    [windows] Avvia con Windows
   *[linux] Avvia all’accesso
}

platform-run-at-startup-desc = { $os ->
    [windows] Avvia DSMaster automaticamente all’accesso a Windows
    [macos] Avvia DSMaster automaticamente all’accesso a macOS
   *[linux] Avvia DSMaster automaticamente all’accesso
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Errore del registro di avvio
    [macos] Errore nell’elemento di login
   *[linux] Errore di avvio automatico
}

platform-drivers-card-title = { $os ->
    [windows] Driver di sistema
   *[linux] Autorizzazioni di sistema
}

platform-settings-subtitle = { $os ->
    [windows] Avvio, notifiche, integrazioni, driver di sistema e configurazione locale
   *[linux] Avvio, notifiche, integrazioni, autorizzazioni di sistema e configurazione locale
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Accessibilità
   *[linux] Controller virtuali
}

platform-vigem-row-desc = { $os ->
    [windows] Emula controller Xbox 360 e DualShock 4
    [macos] Necessaria per inviare comandi del mouse, della tastiera e dei tasti multimediali tramite il controller
   *[linux] Consente di emulare un controller Xbox 360, un mouse e una tastiera
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Monitoraggio input
   *[linux] Accesso al controller
}

platform-hidhide-row-desc = { $os ->
    [windows] Nasconde il DualSense fisico per evitare input doppi
    [macos] Necessario per leggere i report del DualSense via USB o Bluetooth
   *[linux] Consente a DSMaster di leggere il DualSense e nasconderlo ai giochi per evitare input doppi
}

platform-hidhide-row-desc-arm64 = Nasconde il DualSense fisico per evitare input doppi · Installazione manuale su ARM64 (apre la guida)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Controller virtuali e occultamento
   *[linux] DualSense virtuale
}

platform-vds-row-desc = { $os ->
    [windows] Host USB virtuale per emulare DualSense · Usa la connessione diretta con sistemi anti-cheat rigidi
    [macos] L’emulazione di Xbox 360, DS4 e DualSense e l’occultamento del controller non sono disponibili su macOS. Usa la connessione diretta.
   *[linux] Consente a DSMaster di emulare un DualShock 4 o un DualSense · Usa la connessione diretta con sistemi anti-cheat rigidi
}

platform-driver-install-button = { $os ->
    [windows] Installa
    [macos] Apri Impostazioni di Sistema
   *[linux] Configura autorizzazioni
}

platform-driver-status-ok = { $os ->
    [windows] Installato
    [macos] Concessa
   *[linux] Pronto
}

platform-driver-status-missing = { $os ->
    [windows] Mancante
    [macos] Non concessa
   *[linux] Accesso negato
}

platform-driver-phase-downloading = { $os ->
    [windows] Download…
    [macos] Apertura…
   *[linux] Preparazione…
}

platform-driver-phase-running = { $os ->
    [windows] Installazione…
    [macos] Apertura…
   *[linux] Autorizzazione…
}

platform-drivers-missing-hint = { $os ->
    [windows] Fai clic su Installa accanto al driver mancante per avviare il programma ufficiale
    [macos] Apri Impostazioni di Sistema e concedi a DSMaster le autorizzazioni per Monitoraggio input e Accessibilità
   *[linux] Configura le autorizzazioni per consentire a DSMaster di accedere al controller. La password verrà richiesta una sola volta.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Stato dei driver aggiornato
   *[linux] Stato delle autorizzazioni aggiornato
}

platform-custom-popup-desc = { $os ->
    [windows] Usa la notifica in sovrimpressione di DSMaster al posto delle notifiche di Windows
    [macos] Mostra notifiche sul controller con suono facoltativo
   *[linux] Usa la notifica in sovrimpressione di DSMaster al posto delle notifiche desktop
}

platform-driver-install-started = { $os ->
    [windows] Download del programma di installazione di { $name }…
    [macos] Apertura di Impostazioni di Sistema…
   *[linux] Preparazione delle autorizzazioni del dispositivo…
}

platform-driver-install-running = { $os ->
    [windows] Avvio del programma di installazione di { $name }…
    [macos] Apertura di Privacy e sicurezza in Impostazioni di Sistema…
   *[linux] In attesa della password…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } è installato. Riavvia DSMaster per abilitare Xbox 360 e DS4.
    [macos] Impostazioni di Sistema aperte. Concedi l’autorizzazione e riavvia DSMaster se richiesto.
   *[linux] Le autorizzazioni sono pronte. Ricollega il controller per applicarle.
}

platform-driver-installed = { $os ->
    [windows] { $name } è installato
    [macos] Impostazioni di Sistema aperte. Concedi l’autorizzazione e riavvia DSMaster se richiesto.
   *[linux] Le autorizzazioni sono pronte. Ricollega il controller per applicarle.
}

platform-driver-install-incomplete = { $os ->
    [windows] Il programma di installazione di { $name } si è chiuso. Ricontrolla o riavvia il computer se richiesto.
    [macos] Impostazioni di Sistema aperte. Concedi a DSMaster le autorizzazioni di Monitoraggio input e Accessibilità.
   *[linux] La configurazione è completa, ma l’accesso non è ancora attivo. Ricollega il controller o accedi di nuovo, poi fai clic su Ricontrolla.
}

platform-driver-install-failed = { $os ->
    [windows] Impossibile installare { $name }: { $err }
   *[linux] Impossibile configurare le autorizzazioni: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Download del programma di installazione ufficiale di { $name }…
    [macos] Apertura di Impostazioni di Sistema…
   *[linux] Preparazione delle autorizzazioni…
}

platform-driver-footer-running = { $os ->
    [windows] Completa l’installazione di { $name } per proseguire
    [macos] Abilita DSMaster in Impostazioni di Sistema → Privacy e sicurezza
   *[linux] Immetti la password quando richiesto per completare la configurazione
}

action-select = Seleziona…
notice-tray-unavailable-minimized = Area di notifica non rilevata. La finestra è stata ridotta a icona.
notice-reset-to-default = Valore predefinito ripristinato
