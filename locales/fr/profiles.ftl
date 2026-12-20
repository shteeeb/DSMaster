# Profils, associations de jeux et import depuis DSX

profiles-title = Profils
profiles-subtitle = Enregistrez des réglages par jeu et appliquez-les automatiquement lorsque sa fenêtre devient active
profiles-auto-switch = Changement automatique
profiles-import-dsx = Importer depuis DSX
profiles-new = Nouveau profil

profiles-moved-game = { $exe } a été déplacé depuis « { $from } »
profiles-link-game-prompt = Associer un jeu
profiles-clipboard-empty = Le presse-papiers ne contient aucun texte à importer
profiles-clipboard-invalid = Le presse-papiers ne contient aucun profil TOML DSMaster valide
profiles-imported-default-name = Importé
profiles-imported-notice = Profil « { $name } » importé
profiles-dsx-not-installed = DSX n’est installé dans aucune bibliothèque Steam
profiles-dsx-none-found = Aucun profil DSX trouvé
profiles-dsx-imported = { $count ->
    [1] 1 profil DSX importé
   *[other] { $count } profils DSX importés
}
profiles-copied-toml = « { $name } » a été copié dans le presse-papiers
profiles-export-failed = Échec de l’exportation : { $err }

profiles-no-games = Aucun jeu
profiles-games-count = { $count ->
    [one] { $count } jeu
   *[other] { $count } jeux
}
profiles-default-buttons = Boutons par défaut
profiles-remapped-buttons = { $count ->
    [1] 1 bouton réaffecté
   *[other] { $count } boutons réaffectés
}
profiles-summary = { $emu } · Courbe : { $curve } · { $remapped }
profiles-active-badge = Profil actif
profiles-activate = Activer

profiles-controllers-title = Manettes
profiles-controllers-desc = Une manette épinglée conserve ce profil même si un jeu change celui des autres manettes.
profiles-unpin-tip = Désépingler pour suivre le profil actif
profiles-following-active = Suit le profil actif
profiles-use-here = Utiliser ici

profiles-games-title = Jeux
profiles-add-game = Ajouter un jeu
profiles-games-desc-on = Ce profil s’active lorsque la fenêtre de l’un de ces jeux devient active.
profiles-games-desc-off = Le changement automatique est désactivé. Ces jeux ne changeront pas le profil.
profiles-games-empty = Aucun jeu associé pour le moment.
profiles-picker-running = EN COURS D’EXÉCUTION
profiles-picker-recent = UTILISÉS RÉCEMMENT
profiles-picker-empty = Lancez le jeu une première fois pour le voir ici.
profiles-browse-exe = Rechercher le fichier .exe d’un jeu…

profiles-duplicate = Dupliquer
profiles-copy-toml = Copier au format TOML
profiles-reset-settings = Réinitialiser les paramètres
profiles-delete-confirm-msg = Supprimer « { $name } » ? Cette action est irréversible.
profiles-delete-confirm-btn = Confirmer la suppression

profiles-numbered-name = Profil { $number }
