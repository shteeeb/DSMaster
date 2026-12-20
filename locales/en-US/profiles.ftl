# Profiles page, game linking, DSX import

profiles-title = Profiles
profiles-subtitle = Settings for each game, switched automatically when the game is focused
profiles-auto-switch = Auto-switch
profiles-import-dsx = Import DSX
profiles-new = New profile

profiles-moved-game = Moved { $exe } from '{ $from }'
profiles-link-game-prompt = Link game
profiles-clipboard-empty = Clipboard has no text to import
profiles-clipboard-invalid = Clipboard is not valid DSMaster profile TOML
profiles-imported-default-name = Imported
profiles-imported-notice = Imported profile '{ $name }'
profiles-dsx-not-installed = DSX is not installed in any Steam library
profiles-dsx-none-found = No DSX profiles found
profiles-dsx-imported = { $count ->
    [one] Imported 1 DSX profile
   *[other] Imported { $count } DSX profiles
}
profiles-copied-toml = Copied '{ $name }' to the clipboard
profiles-export-failed = Export failed: { $err }

profiles-no-games = No games
profiles-games-count = { $count } games
profiles-default-buttons = Default buttons
profiles-remapped-buttons = { $count ->
    [one] 1 button remapped
   *[other] { $count } buttons remapped
}
profiles-summary = { $emu } · { $curve } curve · { $remapped }
profiles-active-badge = Active profile
profiles-activate = Activate

profiles-controllers-title = Controllers
profiles-controllers-desc = A pinned controller keeps this profile when games switch the others.
profiles-unpin-tip = Unpin: follow the active profile
profiles-following-active = Following active
profiles-use-here = Use here

profiles-games-title = Games
profiles-add-game = Add game
profiles-games-desc-on = This profile turns on when one of these is focused.
profiles-games-desc-off = Auto-switch is off, so these games won't switch profiles.
profiles-games-empty = No games linked yet.
profiles-picker-running = RUNNING NOW
profiles-picker-recent = RECENTLY USED
profiles-picker-empty = Open the game once and it will show up here.
profiles-browse-exe = Browse for a game's .exe…

profiles-duplicate = Duplicate
profiles-copy-toml = Copy as TOML
profiles-reset-settings = Reset settings
profiles-delete-confirm-msg = Delete “{ $name }”? This can't be undone.
profiles-delete-confirm-btn = Confirm delete

profiles-numbered-name = Profile { $number }
