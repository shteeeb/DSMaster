settings-title = Einstellungen

settings-tab-general = Allgemein
settings-tab-drivers = { $os ->
    [windows] Treiber
   *[linux] Berechtigungen
}
settings-tab-integrations = Integrationen
settings-tab-updates = Updates und Daten

settings-language-title = Sprache
settings-language-desc = Anzeigesprache für DSMaster auswählen
settings-language-system = Systemsprache

enum-theme-dark = Dunkel
enum-theme-light = Hell
enum-theme-system = System

enum-appear-auto-white = Auto (Weiß)
enum-appear-auto-black = Auto (Schwarz)
enum-appear-ds-white = DS Weiß
enum-appear-ds-black = DS Schwarz
enum-appear-edge-white = Edge Weiß
enum-appear-edge-black = Edge Schwarz

settings-appearance-title = Darstellung
settings-appearance-subtitle = Farbpalette, Akzentfarbe, Systemdesign und Controllerbild in Benachrichtigungen
settings-appearance-mode = Darstellungsmodus
settings-appearance-mode-desc = Helles, dunkles oder das Systemdesign verwenden
settings-palette-title = Farbpalette
settings-palette-desc = Jede Karte zeigt eine Vorschau von DSMaster in der jeweiligen Palette.
settings-accent-title = Akzentfarbe
settings-accent-default-tip = Die Akzentfarbe von { $palette } verwenden ({ $accent })
settings-accent-lightbar = Lichtleiste
settings-accent-lightbar-tip = Die Farbe der Lichtleiste aus dem aktiven Profil übernehmen und den Kontrast anpassen
settings-accent-desc-lightbar-active = Entspricht der Farbe der Lichtleiste im aktiven Profil (mit angepasstem Kontrast)
settings-accent-desc-lightbar-fallback = Die Standardfarbe der Palette wird verwendet. Aktivieren Sie unter Beleuchtung eine feste oder reaktive Lichtleistenfarbe.
settings-accent-desc-default = Verwendet die Akzentfarbe der aktiven Palette
settings-accent-desc-custom = Gilt für Schalter, Regler, aktive Tabs und Fokusränder
settings-popup-art-title = Controllerbild in Benachrichtigungen
settings-popup-art-desc = Erkennt DualSense und Edge automatisch. Sie können Weiß, Schwarz oder ein bestimmtes Modell wählen.
settings-reduce-motion-title = Bewegung reduzieren
settings-reduce-motion-desc = Deaktiviert Animationen von Steuerelementen, gestaffelte Kartendarstellung und dezente Übergänge

settings-startup-title = Start und Infobereich
settings-no-tray-title = Kein Infobereich erkannt
settings-no-tray-body = Wenn Sie das Fenster schließen, wird DSMaster beendet.
settings-work-bg-title = Im Hintergrund ausführen
settings-work-bg-desc = Beim Schließen des Fensters im Infobereich weiter ausführen
settings-start-min-title = Minimiert starten
settings-start-min-desc = Beim Start direkt und ohne Fenster in den Infobereich wechseln
settings-sep-batt-title = Separates Akkusymbol
settings-hide-to-tray = Im Infobereich ausblenden

settings-drivers-recheck = Erneut prüfen
settings-drivers-finishing = Wird abgeschlossen…
settings-drivers-refreshing = Status von { $name } wird aktualisiert…
settings-drivers-installing-title = { $os ->
    [windows] Treiber wird installiert
   *[linux] Berechtigungen werden eingerichtet
}
settings-drivers-action-rec = Aktion empfohlen
settings-drivers-not-supported = Nicht unterstützt
settings-active-hw-title = Aktive Hardware
settings-active-hw-desc = Aktuell per USB oder Bluetooth erkannte Controller
settings-active-hw-none = Keine Controller erkannt
settings-active-hw-multi = { $count } verbunden · { $model } ({ $transport })

settings-notif-title = Benachrichtigungen
settings-notif-test = Benachrichtigung testen
settings-notif-desktop-title = Desktop-Benachrichtigungen
settings-notif-desktop-desc = Bei Verbindung, Trennung oder niedrigem Akkustand eine Benachrichtigung anzeigen
settings-notif-custom-title = Benutzerdefinierte Pop-up-Benachrichtigungen
settings-notif-sound-title = Benutzerdefinierter Benachrichtigungston
settings-notif-sound-desc = Den ausgewählten Ton abspielen, wenn die Controller-Benachrichtigung erscheint
settings-notif-vol-label = Lautstärke des Benachrichtigungstons
settings-notif-size-title = Größe der benutzerdefinierten Benachrichtigung
settings-notif-size-desc = Aktuelle Skalierung: { $scale } %
settings-notif-conn-title = Verbindungswechsel melden
settings-notif-conn-desc = Bei Verbindung oder Trennung eines DualSense benachrichtigen
settings-notif-low-title = Bei niedrigem Akkustand warnen
settings-notif-low-desc = Beim Unterschreiten des eingestellten Akkustands warnen

settings-integrations-title = Integrationen (CemuHook und DSX-Mods)
settings-dsu-title = CemuHook-/DSU-Server
settings-dsu-desc = Kalibrierte Gyroskop- und Beschleunigungsdaten sowie Touchpad-Daten an Emulatoren senden (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Empfang auf 127.0.0.1:{ $port } · 1 Client
   *[other] Empfang auf 127.0.0.1:{ $port } · { $clients } Clients
}
settings-starting-on-port = Startet auf Port { $port }
settings-dsx-title = DSX-UDP-Modserver
settings-dsx-desc = Empfängt Daten über den DSX-UDP-Port 6969, damit Spielmods adaptive Trigger und LEDs steuern können
settings-dsx-state-active = Steuerung durch Mod aktiv
settings-dsx-state-waiting = Warte auf Mods
settings-dsx-listening = Empfang auf 127.0.0.1:{ $port } · { $state } ({ $packets } Pakete)
settings-dsx-reset-btn = Steuerung durch Mod zurücksetzen
settings-dsx-reset-notice = DSX-Modsteuerung wurde zurückgesetzt

settings-updates-title = Updates
settings-updates-checking = Wird gesucht…
settings-updates-updating = Wird aktualisiert…
settings-updates-check-now = Jetzt suchen
settings-updates-ready = DSMaster v{ $version } ist bereit
settings-updates-verified = Mit SHA-256-Prüfsummen aus GitHub Releases verifiziert.
settings-updates-auto-title = Beim Start nach Updates suchen
settings-updates-auto-desc = Im Hintergrund auf GitHub Releases nach neuen DSMaster-Versionen suchen
settings-updates-installed-title = Installierte Version
settings-updates-installed-desc = Quelle: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Konfiguration und Daten
settings-config-subtitle = Profile und App-Einstellungen werden lokal im TOML-Format gespeichert
settings-config-open-folder = Konfigurationsordner öffnen
settings-config-open-failed = Ordner konnte nicht geöffnet werden: { $err }
settings-config-reload = Vom Datenträger neu laden
settings-config-reloaded = Konfiguration neu geladen
settings-config-reset = Alle Einstellungen zurücksetzen
settings-config-reset-done = Standardeinstellungen wiederhergestellt

updater-available-notice = Update verfügbar: v{ $version }
updater-up-to-date = Aktuell
updater-up-to-date-notice = DSMaster v{ $version } ist aktuell
updater-downloading = DSMaster v{ $version } wird heruntergeladen…
updater-verifying = SHA-256-Prüfsumme für v{ $version } wird geprüft…
updater-extracting = DSMaster v{ $version } wird entpackt…
updater-failed = Update fehlgeschlagen: { $err }
updater-phase-downloading = Wird heruntergeladen…
updater-phase-verifying = Wird überprüft…
updater-phase-extracting = Wird entpackt…
updater-phase-restarting = Wird neu gestartet…
updater-phase-failed = Fehlgeschlagen

updater-checking-releases = GitHub Releases wird geprüft…
