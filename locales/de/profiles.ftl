profiles-title = Profile
profiles-subtitle = Einstellungen pro Spiel, die beim Wechsel zum Spielfenster automatisch angewendet werden
profiles-auto-switch = Automatischer Wechsel
profiles-import-dsx = Aus DSX importieren
profiles-new = Neues Profil

profiles-moved-game = { $exe } wurde aus „{ $from }“ verschoben
profiles-link-game-prompt = Spiel verknüpfen
profiles-clipboard-empty = Die Zwischenablage enthält keinen Text zum Importieren
profiles-clipboard-invalid = Die Zwischenablage enthält kein gültiges DSMaster-Profil im TOML-Format
profiles-imported-default-name = Importiert
profiles-imported-notice = Profil „{ $name }“ importiert
profiles-dsx-not-installed = DSX ist in keiner Steam-Bibliothek installiert
profiles-dsx-none-found = Keine DSX-Profile gefunden
profiles-dsx-imported = { $count ->
    [one] 1 DSX-Profil importiert
   *[other] { $count } DSX-Profile importiert
}
profiles-copied-toml = „{ $name }“ wurde in die Zwischenablage kopiert
profiles-export-failed = Export fehlgeschlagen: { $err }

profiles-no-games = Keine Spiele
profiles-games-count = { $count } Spiele
profiles-default-buttons = Standardbelegung
profiles-remapped-buttons = { $count ->
    [one] 1 Taste neu belegt
   *[other] { $count } Tasten neu belegt
}
profiles-summary = { $emu } · Kurve: { $curve } · { $remapped }
profiles-active-badge = Aktives Profil
profiles-activate = Aktivieren

profiles-controllers-title = Controller
profiles-controllers-desc = Ein angehefteter Controller behält dieses Profil, wenn ein Spiel das Profil der anderen Controller wechselt.
profiles-unpin-tip = Anheftung lösen und dem aktiven Profil folgen
profiles-following-active = Folgt dem aktiven Profil
profiles-use-here = Hier verwenden

profiles-games-title = Spiele
profiles-add-game = Spiel hinzufügen
profiles-games-desc-on = Dieses Profil wird aktiviert, sobald das Fenster eines dieser Spiele den Fokus erhält.
profiles-games-desc-off = Der automatische Wechsel ist ausgeschaltet. Diese Spiele lösen keinen Profilwechsel aus.
profiles-games-empty = Noch keine Spiele verknüpft.
profiles-picker-running = LÄUFT GERADE
profiles-picker-recent = ZULETZT VERWENDET
profiles-picker-empty = Starten Sie das Spiel einmal, damit es hier erscheint.
profiles-browse-exe = Nach der .exe-Datei eines Spiels suchen…

profiles-duplicate = Duplizieren
profiles-copy-toml = Als TOML kopieren
profiles-reset-settings = Einstellungen zurücksetzen
profiles-delete-confirm-msg = „{ $name }“ löschen? Dies kann nicht rückgängig gemacht werden.
profiles-delete-confirm-btn = Löschen bestätigen

profiles-numbered-name = Profil { $number }
