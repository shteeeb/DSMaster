settings-title = Impostazioni

settings-tab-general = Generali
settings-tab-drivers = { $os ->
    [windows] Driver
   *[linux] Autorizzazioni
}
settings-tab-integrations = Integrazioni
settings-tab-updates = Aggiornamenti e dati

settings-language-title = Lingua
settings-language-desc = Scegli la lingua dell’interfaccia di DSMaster
settings-language-system = Lingua di sistema

enum-theme-dark = Scuro
enum-theme-light = Chiaro
enum-theme-system = Sistema

enum-appear-auto-white = Auto (bianco)
enum-appear-auto-black = Auto (nero)
enum-appear-ds-white = DS bianco
enum-appear-ds-black = DS nero
enum-appear-edge-white = Edge bianco
enum-appear-edge-black = Edge nero

settings-appearance-title = Aspetto
settings-appearance-subtitle = Tavolozza, colore di accento, tema del sistema e immagine del controller nelle notifiche
settings-appearance-mode = Modalità di visualizzazione
settings-appearance-mode-desc = Scegli tra tema scuro, tema chiaro o tema del sistema
settings-palette-title = Tavolozza dei colori
settings-palette-desc = Ogni scheda mostra un’anteprima di DSMaster con quella tavolozza.
settings-accent-title = Colore di accento
settings-accent-default-tip = Usa il colore di accento di { $palette } ({ $accent })
settings-accent-lightbar = Barra luminosa
settings-accent-lightbar-tip = Riprendi il colore della barra luminosa del profilo attivo con un contrasto adeguato
settings-accent-desc-lightbar-active = Usa lo stesso colore della barra luminosa del profilo attivo, con contrasto regolato
settings-accent-desc-lightbar-fallback = È in uso il colore della tavolozza. Attiva un colore fisso o reattivo in Illuminazione.
settings-accent-desc-default = Usa il colore di accento della tavolozza attiva
settings-accent-desc-custom = Si applica a interruttori, cursori, schede attive e contorni del focus
settings-popup-art-title = Immagine del controller nelle notifiche
settings-popup-art-desc = Rileva automaticamente DualSense o Edge. Puoi scegliere bianco, nero o un modello specifico.
settings-reduce-motion-title = Riduci le animazioni
settings-reduce-motion-desc = Disattiva le animazioni dei controlli, la comparsa progressiva delle schede e le transizioni dell’interfaccia

settings-startup-title = Avvio e area di notifica
settings-no-tray-title = Area di notifica non rilevata
settings-no-tray-body = La chiusura della finestra terminerà DSMaster.
settings-work-bg-title = Esegui in background
settings-work-bg-desc = Continua l’esecuzione nell’area di notifica dopo aver chiuso la finestra
settings-start-min-title = Avvia ridotto a icona
settings-start-min-desc = All’avvio, mostra DSMaster nell’area di notifica senza aprire la finestra
settings-sep-batt-title = Icona della batteria separata
settings-hide-to-tray = Nascondi nell’area di notifica

settings-drivers-recheck = Ricontrolla
settings-drivers-finishing = Completamento…
settings-drivers-refreshing = Aggiornamento dello stato di { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Installazione del driver
   *[linux] Configurazione delle autorizzazioni
}
settings-drivers-action-rec = Azione consigliata
settings-drivers-not-supported = Non supportato
settings-active-hw-title = Hardware attivo
settings-active-hw-desc = Controller rilevati tramite USB o Bluetooth
settings-active-hw-none = Nessun controller rilevato
settings-active-hw-multi = { $count } connessi · { $model } ({ $transport })

settings-notif-title = Notifiche
settings-notif-test = Prova notifica
settings-notif-desktop-title = Notifiche desktop
settings-notif-desktop-desc = Mostra notifiche in caso di connessione, disconnessione o batteria scarica
settings-notif-custom-title = Notifiche personalizzate
settings-notif-sound-title = Suono di notifica personalizzato
settings-notif-sound-desc = Riproduce un suono personalizzato quando compare la notifica del controller
settings-notif-vol-label = Volume del suono di notifica
settings-notif-size-title = Dimensioni delle notifiche personalizzate
settings-notif-size-desc = Scala attuale: { $scale }%
settings-notif-conn-title = Avvisi di connessione e disconnessione
settings-notif-conn-desc = Avvisa quando si connette o disconnette un DualSense
settings-notif-low-title = Avvisi di batteria scarica
settings-notif-low-desc = Avvisa quando la batteria raggiunge la soglia di carica bassa

settings-integrations-title = Integrazioni (CemuHook e mod DSX)
settings-dsu-title = Server CemuHook / DSU
settings-dsu-desc = Invia giroscopio e accelerometro calibrati e dati del touchpad agli emulatori (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] In ascolto su 127.0.0.1:{ $port } · 1 client
   *[other] In ascolto su 127.0.0.1:{ $port } · { $clients } client
}
settings-starting-on-port = Avvio sulla porta { $port }
settings-dsx-title = Server UDP per mod DSX
settings-dsx-desc = Ascolta sulla porta UDP di DSX (6969) per consentire ai mod di controllare i grilletti adattivi e i LED
settings-dsx-state-active = Controllo del mod attivo
settings-dsx-state-waiting = In attesa dei mod
settings-dsx-listening = In ascolto su 127.0.0.1:{ $port } · { $state } ({ $packets } pacchetti)
settings-dsx-reset-btn = Rimuovi il controllo del mod
settings-dsx-reset-notice = Il controllo del mod DSX è stato rimosso

settings-updates-title = Aggiornamenti
settings-updates-checking = Verifica in corso…
settings-updates-updating = Aggiornamento…
settings-updates-check-now = Controlla ora
settings-updates-ready = DSMaster v{ $version } è pronto
settings-updates-verified = Verificato con i checksum SHA-256 di GitHub Releases.
settings-updates-auto-title = Controlla aggiornamenti all’avvio
settings-updates-auto-desc = Cerca nuove versioni su GitHub Releases in background
settings-updates-installed-title = Versione installata
settings-updates-installed-desc = Fonte: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Configurazione e dati
settings-config-subtitle = I profili e le preferenze dell’app sono salvati localmente in formato TOML
settings-config-open-folder = Apri cartella di configurazione
settings-config-open-failed = Impossibile aprire la cartella: { $err }
settings-config-reload = Ricarica dal disco
settings-config-reloaded = Configurazione ricaricata
settings-config-reset = Ripristina tutte le impostazioni
settings-config-reset-done = Impostazioni predefinite ripristinate

updater-available-notice = Aggiornamento disponibile: v{ $version }
updater-up-to-date = Aggiornato
updater-up-to-date-notice = DSMaster v{ $version } è aggiornato
updater-downloading = Download di DSMaster v{ $version }…
updater-verifying = Verifica del checksum SHA-256 di v{ $version }…
updater-extracting = Estrazione di DSMaster v{ $version }…
updater-failed = Aggiornamento non riuscito: { $err }
updater-phase-downloading = Download…
updater-phase-verifying = Verifica…
updater-phase-extracting = Estrazione…
updater-phase-restarting = Riavvio…
updater-phase-failed = Non riuscito

updater-checking-releases = Ricerca su GitHub Releases…
