# Paramètres généraux, autorisations système, intégrations et mises à jour

settings-title = Paramètres

settings-tab-general = Général
settings-tab-drivers = { $os ->
    [windows] Pilotes
   *[linux] Autorisations
}
settings-tab-integrations = Intégrations
settings-tab-updates = Mises à jour et données

settings-language-title = Langue
settings-language-desc = Choisissez la langue d’affichage de DSMaster
settings-language-system = Langue du système

enum-theme-dark = Sombre
enum-theme-light = Clair
enum-theme-system = Système

enum-appear-auto-white = Auto (blanc)
enum-appear-auto-black = Auto (noir)
enum-appear-ds-white = DS blanche
enum-appear-ds-black = DS noire
enum-appear-edge-white = Edge blanche
enum-appear-edge-black = Edge noire

settings-appearance-title = Apparence
settings-appearance-subtitle = Palette, couleur d’accentuation, thème du système et illustration de la manette dans les notifications
settings-appearance-mode = Mode d’affichage
settings-appearance-mode-desc = Choisissez le thème sombre, clair ou celui du système
settings-palette-title = Palette de couleurs
settings-palette-desc = Chaque carte donne un aperçu de DSMaster dans cette palette.
settings-accent-title = Couleur d’accentuation
settings-accent-default-tip = Utiliser la couleur d’accentuation de { $palette } ({ $accent })
settings-accent-lightbar = Barre lumineuse
settings-accent-lightbar-tip = Reprendre la couleur de la barre lumineuse du profil actif en ajustant le contraste
settings-accent-desc-lightbar-active = Reprend la couleur de la barre lumineuse du profil actif avec un contraste ajusté
settings-accent-desc-lightbar-fallback = La couleur de la palette est utilisée. Activez une couleur fixe ou réactive dans Éclairage.
settings-accent-desc-default = Utilise la couleur d’accentuation de la palette active
settings-accent-desc-custom = S’applique aux interrupteurs, curseurs, onglets actifs et contours de focus
settings-popup-art-title = Illustration de la manette dans les notifications
settings-popup-art-desc = Détecte automatiquement les modèles DualSense et Edge. Vous pouvez choisir le blanc, le noir ou un modèle précis.
settings-reduce-motion-title = Réduire les animations
settings-reduce-motion-desc = Désactive les animations des commandes et des cartes ainsi que les transitions discrètes

settings-startup-title = Démarrage et zone de notification
settings-no-tray-title = Aucune zone de notification détectée
settings-no-tray-body = Fermer la fenêtre quittera DSMaster.
settings-work-bg-title = Exécution en arrière-plan
settings-work-bg-desc = Laisse DSMaster actif dans la zone de notification à la fermeture de la fenêtre
settings-start-min-title = Démarrer en mode réduit
settings-start-min-desc = Démarre DSMaster dans la zone de notification sans ouvrir la fenêtre
settings-sep-batt-title = Icône de batterie distincte
settings-hide-to-tray = Réduire dans la zone de notification

settings-drivers-recheck = Vérifier à nouveau
settings-drivers-finishing = Finalisation…
settings-drivers-refreshing = Actualisation de l’état de { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Installation du pilote
   *[linux] Configuration des autorisations
}
settings-drivers-action-rec = Action recommandée
settings-drivers-not-supported = Non pris en charge
settings-active-hw-title = Matériel actif
settings-active-hw-desc = Manettes détectées en USB ou en Bluetooth
settings-active-hw-none = Aucune manette détectée
settings-active-hw-multi = { $count } connectées · { $model } ({ $transport })

settings-notif-title = Notifications
settings-notif-test = Tester la notification
settings-notif-desktop-title = Notifications du système
settings-notif-desktop-desc = Affiche une notification à la connexion, à la déconnexion ou lorsque la batterie est faible
settings-notif-custom-title = Notifications personnalisées
settings-notif-sound-title = Son de notification personnalisé
settings-notif-sound-desc = Joue le son personnalisé lorsqu’une notification de manette s’affiche
settings-notif-vol-label = Volume du son de notification
settings-notif-size-title = Taille des notifications personnalisées
settings-notif-size-desc = Échelle actuelle : { $scale } %
settings-notif-conn-title = Alertes de connexion et de déconnexion
settings-notif-conn-desc = Envoie une notification lorsqu’une DualSense est connectée ou déconnectée
settings-notif-low-title = Alertes de batterie faible
settings-notif-low-desc = Prévient quand la batterie atteint le seuil d’alerte

settings-integrations-title = Intégrations (CemuHook et mods DSX)
settings-dsu-title = Serveur CemuHook / DSU
settings-dsu-desc = Transmet aux émulateurs les données calibrées du gyroscope et de l’accéléromètre ainsi que celles du pavé tactile (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] À l’écoute sur 127.0.0.1:{ $port } · { $clients } client
   *[other] À l’écoute sur 127.0.0.1:{ $port } · { $clients } clients
}
settings-starting-on-port = Démarrage sur le port { $port }
settings-dsx-title = Serveur UDP pour les mods DSX
settings-dsx-desc = Écoute sur le port UDP de DSX (6969) pour que les mods de jeu puissent piloter les gâchettes adaptatives et les LED
settings-dsx-state-active = Contrôle par un mod actif
settings-dsx-state-waiting = En attente de mods
settings-dsx-listening = À l’écoute sur 127.0.0.1:{ $port } · { $state } ({ $packets } paquets)
settings-dsx-reset-btn = Désactiver le contrôle par le mod
settings-dsx-reset-notice = Le contrôle par le mod DSX a été désactivé

settings-updates-title = Mises à jour
settings-updates-checking = Recherche…
settings-updates-updating = Mise à jour…
settings-updates-check-now = Rechercher maintenant
settings-updates-ready = DSMaster v{ $version } est prêt
settings-updates-verified = Vérification effectuée avec les sommes SHA-256 de GitHub Releases.
settings-updates-auto-title = Rechercher les mises à jour au démarrage
settings-updates-auto-desc = Recherche en arrière-plan les nouvelles versions de DSMaster sur GitHub Releases
settings-updates-installed-title = Version installée
settings-updates-installed-desc = Source : GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Configuration et données
settings-config-subtitle = Les profils et les préférences sont enregistrés localement au format TOML
settings-config-open-folder = Ouvrir le dossier de configuration
settings-config-open-failed = Impossible d’ouvrir le dossier : { $err }
settings-config-reload = Recharger depuis le disque
settings-config-reloaded = Configuration rechargée
settings-config-reset = Réinitialiser tous les paramètres
settings-config-reset-done = Les paramètres par défaut ont été rétablis

updater-available-notice = Mise à jour disponible : v{ $version }
updater-up-to-date = À jour
updater-up-to-date-notice = DSMaster v{ $version } est à jour
updater-downloading = Téléchargement de DSMaster v{ $version }…
updater-verifying = Vérification de la somme SHA-256 de la version v{ $version }…
updater-extracting = Extraction de DSMaster v{ $version }…
updater-failed = Échec de la mise à jour : { $err }
updater-phase-downloading = Téléchargement…
updater-phase-verifying = Vérification…
updater-phase-extracting = Extraction…
updater-phase-restarting = Redémarrage…
updater-phase-failed = Échec

updater-checking-releases = Recherche sur GitHub Releases…
