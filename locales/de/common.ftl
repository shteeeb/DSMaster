app-name = DSMaster

action-cancel = Abbrechen
action-save = Speichern
action-close = Schließen
action-apply = Übernehmen
action-reset = Zurücksetzen
action-delete = Löschen
action-remove = Entfernen
action-add = Hinzufügen
action-browse = Durchsuchen
action-open = Öffnen
action-copy = Kopieren
action-copied = Kopiert
action-done = Fertig
action-confirm = Bestätigen
action-enable = Aktivieren
action-disable = Deaktivieren
action-refresh = Aktualisieren
action-retry = Erneut versuchen
action-dismiss = Ausblenden
action-dismiss-esc = Ausblenden (Esc)
action-disconnect = Trennen
action-later = Später
action-not-now = Jetzt nicht
action-import = Importieren

state-on = An
state-off = Aus
state-enabled = Aktiviert
state-disabled = Deaktiviert
state-auto = Automatisch
state-none = Keine
state-default = Standard
state-active = Aktiv
state-ready = Bereit
state-idle = Inaktiv
state-connected = Verbunden
state-disconnected = Getrennt
state-unknown = Unbekannt
state-charging = Wird geladen

emu-passthrough = Direktmodus
emu-off = Aus
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Bluetooth-Audio
audio-route-bt-haptics = Bluetooth-Haptik
audio-route-headset = Headset
audio-route-usb = USB-Audio
audio-route-idle = Inaktiv

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 wurde nicht erkannt. Installieren Sie vadimgrn/usbip-win2 für den virtuellen DualSense.
    [macos] Die DualSense-Emulation ist unter macOS nicht verfügbar. Verwenden Sie den Direktmodus.
   *[linux] Richten Sie unter Einstellungen → Systemberechtigungen den virtuellen DualSense ein, um einen DualShock 4 oder DualSense zu emulieren.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus wurde nicht erkannt. Installieren Sie Nefarius ViGEmBus.
    [macos] Die Controlleremulation ist unter macOS nicht verfügbar. Verwenden Sie den Direktmodus.
   *[linux] Richten Sie unter Einstellungen → Systemberechtigungen die virtuellen Controller ein, um einen Xbox-360-Controller zu emulieren.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Einen virtuellen USB-DualSense über usbip-win2 emulieren
   *[linux] Einen virtuellen DualSense emulieren
}

platform-vds-tooltip-missing = { $os ->
    [windows] Der Treiber usbip-win2 (vadimgrn/usbip-win2) muss manuell installiert werden
    [macos] Unter macOS nicht verfügbar. Verwenden Sie den Direktmodus.
   *[linux] Berechtigungen erforderlich. Öffnen Sie Einstellungen → Systemberechtigungen.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Der HidHide-Treiber ist nicht installiert
    [macos] Das Ausblenden des physischen Controllers wird unter macOS nicht unterstützt
   *[linux] Zum Ausblenden sind Berechtigungen erforderlich. Öffnen Sie Einstellungen → Systemberechtigungen.
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide-Fehler
   *[linux] Der Controller konnte nicht ausgeblendet werden
}

platform-cloak-tooltip-on = { $os ->
    [windows] Der physische DualSense ist mit HidHide ausgeblendet. Zum Einblenden klicken.
   *[linux] Der physische DualSense ist für Spiele und Apps ausgeblendet. Zum Einblenden klicken.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Physischen DualSense mit HidHide ausblenden, um doppelte Eingaben zu vermeiden
    [macos] Der physische DualSense lässt sich unter macOS nicht ausblenden
   *[linux] Physischen DualSense für Spiele ausblenden, um doppelte Eingaben zu vermeiden
}

platform-audio-device-card-title = { $os ->
    [windows] Windows-Audiogerät (Lautsprecher und Mikrofon)
    [macos] Systemaudiogerät (CoreAudio)
   *[linux] Systemaudiogerät (PipeWire oder PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Der Treiber usbip-win2 ist erforderlich, um virtuelle Audiogeräte in Windows zu registrieren.
    [macos] Virtuelle Systemaudiogeräte erfordern unter macOS ein CoreAudio-HAL-Plug-in.
   *[linux] Zum Erstellen der DualSense-Audiogeräte sind Geräteberechtigungen erforderlich.
}

platform-usb-mic-note = { $os ->
    [windows] Bei einer USB-Verbindung verhält sich das Controller-Mikrofon wie ein normales USB-Mikrofon. Wählen Sie in den Windows-Soundeinstellungen oder Ihrer App „DualSense Wireless Controller“ als Eingang. Die Anzeige oben zeigt den Pegel des Bluetooth-Mikrofons.
    [macos] Wählen Sie für das Controller-Mikrofon per USB unter Systemeinstellungen → Ton oder in Ihrer App „DualSense Wireless Controller“ als Eingabegerät.
   *[linux] Wählen Sie für das Controller-Mikrofon per USB in Ihren Soundeinstellungen oder Ihrer App „DualSense Wireless Controller“ als Eingabegerät.
}

platform-open-driver-settings = { $os ->
    [windows] Treibereinstellungen öffnen
   *[linux] Berechtigungseinstellungen öffnen
}

platform-audio-cloak-warning = { $os ->
    [windows] Aktivieren Sie HidHide und einen virtuellen Controller, um das Bluetooth-Mikrofon ohne unerwünschte Steam-Eingaben zu verwenden.
    [macos] Verbinden Sie den DualSense per USB, um sein Mikrofon direkt in den macOS-Toneinstellungen zu verwenden.
   *[linux] Blenden Sie den physischen Controller aus und aktivieren Sie einen virtuellen, um das Bluetooth-Mikrofon ohne doppelte Eingaben zu verwenden. Steam Input erkennt den Controller möglicherweise weiterhin.
}

platform-audio-speaker-desc = { $os ->
    [windows] Registriert einen Lautsprecherausgang in den Windows-Soundeinstellungen
    [macos] Virtueller Lautsprecherausgang. Unter macOS ist ein CoreAudio-HAL-Plug-in erforderlich.
   *[linux] Erstellt einen DualSense-Lautsprecherausgang in PipeWire oder PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Registriert einen Mikrofoneingang in den Windows-Soundeinstellungen
    [macos] Virtueller Mikrofoneingang. Unter macOS ist ein CoreAudio-HAL-Plug-in erforderlich.
   *[linux] Erstellt einen DualSense-Mikrofoneingang in PipeWire oder PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Windows-Mikrofon
    [macos] Mac-Mikrofon
   *[linux] Systemmikrofon
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Mikrofontaste steuert das Windows-Mikrofon
   *[linux] Mikrofontaste steuert das Systemmikrofon
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Schaltet das Standardmikrofon von Windows stumm und synchronisiert die orange LED. Eine benutzerdefinierte Belegung der Stummschalttaste wird deaktiviert.
    [macos] Schaltet das Standardmikrofon von CoreAudio stumm und synchronisiert die orange LED. Eine benutzerdefinierte Belegung der Stummschalttaste wird deaktiviert.
   *[linux] Schaltet das Standardmikrofon von PipeWire oder PulseAudio stumm und synchronisiert die orange LED. Eine benutzerdefinierte Belegung der Stummschalttaste wird deaktiviert.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Die Stummschalttaste steuert das Windows-Mikrofon. Deaktivieren Sie oben „Mikrofontaste steuert das Windows-Mikrofon“, um die Belegung oder das Tastenkürzel zu ändern.
   *[linux] Die Stummschalttaste steuert das Systemmikrofon. Deaktivieren Sie oben „Mikrofontaste steuert das Systemmikrofon“, um die Belegung oder das Tastenkürzel zu ändern.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Beliebige Taste drücken… (Esc zum Abbrechen)
   *[linux] In diesem Fenster eine beliebige Taste drücken… (Esc zum Abbrechen)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Taste für diesen Schritt drücken… (Esc zum Abbrechen)
   *[linux] In diesem Fenster die Taste für diesen Schritt drücken… (Esc zum Abbrechen)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Zeigt den aktuellen Akkustand in einem separaten Symbol an, solange ein Controller verbunden ist. Heften Sie es einmal an, damit es beim Trennen automatisch ausgeblendet wird.
    [macos] Zeigt den aktuellen Akkustand in einem separaten Menüleistensymbol an, solange ein Controller verbunden ist.
   *[linux] Zeigt den aktuellen Akkustand in einem separaten Symbol im Infobereich an, solange ein Controller verbunden ist.
}

platform-run-at-startup-title = { $os ->
    [windows] Mit Windows starten
   *[linux] Bei der Anmeldung starten
}

platform-run-at-startup-desc = { $os ->
    [windows] DSMaster bei der Windows-Anmeldung automatisch starten
    [macos] DSMaster bei der macOS-Anmeldung automatisch starten
   *[linux] DSMaster bei der Anmeldung automatisch starten
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Fehler in der Autostart-Registrierung
    [macos] Fehler beim Anmeldeobjekt
   *[linux] Autostartfehler
}

platform-drivers-card-title = { $os ->
    [windows] Systemtreiber
   *[linux] Systemberechtigungen
}

platform-settings-subtitle = { $os ->
    [windows] Autostart, Benachrichtigungen, Integrationen, Systemtreiber und lokale Konfiguration
   *[linux] Autostart, Benachrichtigungen, Integrationen, Systemberechtigungen und lokale Konfiguration
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Bedienungshilfen
   *[linux] Virtuelle Controller
}

platform-vigem-row-desc = { $os ->
    [windows] Emuliert virtuelle Xbox-360- und DualShock-4-Controller
    [macos] Für Maus-, Tastatur- und Medieneingaben über die Controllerbelegung erforderlich
   *[linux] Ermöglicht die Emulation eines Xbox-360-Controllers, einer Maus und einer Tastatur
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Eingabeüberwachung
   *[linux] Controllerzugriff
}

platform-hidhide-row-desc = { $os ->
    [windows] Blendet den physischen DualSense aus, um doppelte Eingaben zu vermeiden
    [macos] Zum Lesen von DualSense-Berichten über USB und Bluetooth erforderlich
   *[linux] Erlaubt DSMaster, den DualSense zu lesen und vor Spielen zu verbergen
}

platform-hidhide-row-desc-arm64 = Blendet den physischen DualSense aus, um doppelte Eingaben zu vermeiden · Manuelle ARM64-Installation (öffnet die Anleitung)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Virtuelle Controller und Ausblenden
   *[linux] Virtueller DualSense
}

platform-vds-row-desc = { $os ->
    [windows] Virtueller USB-Host zur DualSense-Emulation · Bei striktem Anti-Cheat den Direktmodus verwenden
    [macos] Xbox-360-, DS4- und DualSense-Emulation und Ausblenden sind unter macOS nicht verfügbar. Verwenden Sie den Direktmodus.
   *[linux] Ermöglicht DualShock-4- oder DualSense-Emulation · Bei striktem Anti-Cheat den Direktmodus verwenden
}

platform-driver-install-button = { $os ->
    [windows] Installieren
    [macos] Systemeinstellungen öffnen
   *[linux] Berechtigungen einrichten
}

platform-driver-status-ok = { $os ->
    [windows] Installiert
    [macos] Erteilt
   *[linux] Bereit
}

platform-driver-status-missing = { $os ->
    [windows] Fehlt
    [macos] Nicht erteilt
   *[linux] Kein Zugriff
}

platform-driver-phase-downloading = { $os ->
    [windows] Wird heruntergeladen…
    [macos] Wird geöffnet…
   *[linux] Wird vorbereitet…
}

platform-driver-phase-running = { $os ->
    [windows] Wird installiert…
    [macos] Wird geöffnet…
   *[linux] Wird autorisiert…
}

platform-drivers-missing-hint = { $os ->
    [windows] Klicken Sie bei fehlenden Treibern auf Installieren, um das offizielle Installationsprogramm zu starten
    [macos] Öffnen Sie die Systemeinstellungen und erlauben Sie DSMaster die Eingabeüberwachung und den Zugriff auf Bedienungshilfen
   *[linux] Richten Sie die Berechtigungen ein, um DSMaster Zugriff auf den Controller zu geben. Das Passwort wird einmal abgefragt.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Treiberstatus aktualisiert
   *[linux] Berechtigungsstatus aktualisiert
}

platform-custom-popup-desc = { $os ->
    [windows] Controller-Overlay von DSMaster anstelle der Windows-Standardbenachrichtigungen anzeigen
    [macos] Controllerstatus mit optionalem Signalton melden
   *[linux] Controller-Overlay von DSMaster anstelle der Standard-Desktop-Benachrichtigungen anzeigen
}

platform-driver-install-started = { $os ->
    [windows] Installationsprogramm für { $name } wird heruntergeladen…
    [macos] Systemeinstellungen werden geöffnet…
   *[linux] Einrichtung der Geräteberechtigungen wird vorbereitet…
}

platform-driver-install-running = { $os ->
    [windows] Installationsprogramm für { $name } wird ausgeführt…
    [macos] „Datenschutz & Sicherheit“ wird in den Systemeinstellungen geöffnet…
   *[linux] Warte auf Ihr Passwort…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } wurde installiert. Starten Sie DSMaster neu, um Xbox 360 und DS4 zu aktivieren.
    [macos] Systemeinstellungen geöffnet. Erteilen Sie die Berechtigung und starten Sie DSMaster neu, falls Sie dazu aufgefordert werden.
   *[linux] Die Berechtigungen sind eingerichtet. Verbinden Sie den Controller erneut, um sie anzuwenden.
}

platform-driver-installed = { $os ->
    [windows] { $name } wurde installiert
    [macos] Systemeinstellungen geöffnet. Erteilen Sie die Berechtigung und starten Sie DSMaster neu, falls Sie dazu aufgefordert werden.
   *[linux] Die Berechtigungen sind eingerichtet. Verbinden Sie den Controller erneut, um sie anzuwenden.
}

platform-driver-install-incomplete = { $os ->
    [windows] Das Installationsprogramm für { $name } wurde geschlossen. Prüfen Sie erneut oder starten Sie bei Aufforderung neu.
    [macos] Systemeinstellungen geöffnet. Gewähren Sie DSMaster Eingabeüberwachung und Bedienungshilfen.
   *[linux] Die Einrichtung ist abgeschlossen, der Zugriff ist aber noch nicht aktiv. Verbinden Sie den Controller erneut oder melden Sie sich neu an. Klicken Sie danach auf „Erneut prüfen“.
}

platform-driver-install-failed = { $os ->
    [windows] Installation von { $name } fehlgeschlagen: { $err }
   *[linux] Berechtigungen konnten nicht eingerichtet werden: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Offizielles Installationsprogramm für { $name } wird heruntergeladen…
    [macos] Systemeinstellungen werden geöffnet…
   *[linux] Einrichtung der Berechtigungen wird vorbereitet…
}

platform-driver-footer-running = { $os ->
    [windows] Schließen Sie die Installation von { $name } ab, um fortzufahren
    [macos] Aktivieren Sie DSMaster unter Systemeinstellungen → Datenschutz & Sicherheit
   *[linux] Geben Sie bei Aufforderung Ihr Passwort ein, um die Einrichtung abzuschließen
}

action-select = Auswählen…
notice-tray-unavailable-minimized = Kein Infobereich erkannt. Das Fenster wurde minimiert.
notice-reset-to-default = Auf Standard zurückgesetzt
