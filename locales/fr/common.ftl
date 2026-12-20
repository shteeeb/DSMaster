app-name = DSMaster

action-cancel = Annuler
action-save = Enregistrer
action-close = Fermer
action-apply = Appliquer
action-reset = Réinitialiser
action-delete = Supprimer
action-remove = Retirer
action-add = Ajouter
action-browse = Parcourir
action-open = Ouvrir
action-copy = Copier
action-copied = Copié
action-done = Terminé
action-confirm = Confirmer
action-enable = Activer
action-disable = Désactiver
action-refresh = Actualiser
action-retry = Réessayer
action-dismiss = Ignorer
action-dismiss-esc = Ignorer (Échap)
action-disconnect = Déconnecter
action-later = Plus tard
action-not-now = Pas maintenant
action-import = Importer

state-on = Activé
state-off = Désactivé
state-enabled = Activé
state-disabled = Désactivé
state-auto = Automatique
state-none = Aucun
state-default = Par défaut
state-active = Actif
state-ready = Prêt
state-idle = Inactif
state-connected = Connecté
state-disconnected = Déconnecté
state-unknown = Inconnu
state-charging = En charge

emu-passthrough = Connexion directe
emu-off = Désactivée
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Audio Bluetooth
audio-route-bt-haptics = Retour haptique Bluetooth
audio-route-headset = Casque avec micro
audio-route-usb = Audio USB
audio-route-idle = Inactif

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 est introuvable. Installez vadimgrn/usbip-win2 pour utiliser une DualSense virtuelle.
    [macos] L’émulation DualSense est indisponible sous macOS. Utilisez la connexion directe.
   *[linux] Pour émuler une DualShock 4 ou une DualSense, configurez DualSense virtuelle dans Paramètres → Autorisations système.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus est introuvable. Installez Nefarius ViGEmBus.
    [macos] L’émulation de manette est indisponible sous macOS. Utilisez la connexion directe.
   *[linux] Pour émuler une manette Xbox 360, configurez Manettes virtuelles dans Paramètres → Autorisations système.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Émuler une DualSense USB virtuelle via usbip-win2
   *[linux] Émuler une DualSense virtuelle
}

platform-vds-tooltip-missing = { $os ->
    [windows] Nécessite l’installation du pilote usbip-win2 (vadimgrn/usbip-win2)
    [macos] Indisponible sous macOS. Utilisez la connexion directe.
   *[linux] Nécessite des autorisations. Consultez Paramètres → Autorisations système.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Le pilote HidHide est absent
    [macos] Le masquage de la manette physique est indisponible sous macOS
   *[linux] Pour masquer la manette, configurez les autorisations dans Paramètres → Autorisations système.
}

platform-cloak-error-prefix = { $os ->
    [windows] Erreur HidHide
   *[linux] Impossible de masquer la manette
}

platform-cloak-tooltip-on = { $os ->
    [windows] La DualSense physique est masquée par HidHide. Cliquez pour la rendre visible.
   *[linux] La DualSense physique est masquée aux jeux et aux applications. Cliquez pour la rendre visible.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Masquez la DualSense physique avec HidHide pour éviter les entrées en double
    [macos] Le masquage de la DualSense physique est indisponible sous macOS
   *[linux] Masquez la DualSense physique aux jeux pour éviter les entrées en double
}

platform-audio-device-card-title = { $os ->
    [windows] Périphérique audio Windows (haut-parleur et micro)
    [macos] Périphérique audio du système (CoreAudio)
   *[linux] Périphérique audio du système (PipeWire ou PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Le pilote usbip-win2 est requis pour enregistrer des périphériques audio virtuels dans Windows.
    [macos] Un module HAL CoreAudio est requis pour créer des périphériques audio virtuels sous macOS.
   *[linux] Des autorisations sont nécessaires pour créer les périphériques audio de la DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] En USB, le micro de la manette fonctionne comme un micro USB standard. Choisissez « DualSense Wireless Controller » comme entrée dans les paramètres audio de Windows ou dans votre application. Le vu-mètre ci-dessus correspond au micro Bluetooth.
    [macos] Pour utiliser le micro de la manette en USB, choisissez « DualSense Wireless Controller » comme entrée dans Réglages Système → Son ou dans votre application.
   *[linux] Pour utiliser le micro de la manette en USB, choisissez « DualSense Wireless Controller » comme entrée dans vos réglages audio ou dans votre application.
}

platform-open-driver-settings = { $os ->
    [windows] Ouvrir les paramètres des pilotes
   *[linux] Ouvrir les paramètres d’autorisations
}

platform-audio-cloak-warning = { $os ->
    [windows] Masquez la manette via HidHide et activez une manette virtuelle pour utiliser le micro Bluetooth sans déclencher d’entrées parasites dans Steam.
    [macos] Branchez la DualSense en USB pour sélectionner son micro dans les réglages Son de macOS.
   *[linux] Masquez la manette physique et activez une manette virtuelle pour utiliser le micro Bluetooth sans entrées en double dans les jeux. Steam Input peut encore détecter la manette.
}

platform-audio-speaker-desc = { $os ->
    [windows] Enregistre une sortie haut-parleur dans les paramètres audio de Windows
    [macos] Sortie haut-parleur virtuelle. Un module HAL CoreAudio est requis sous macOS.
   *[linux] Crée une sortie haut-parleur DualSense dans PipeWire ou PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Enregistre une entrée micro dans les paramètres audio de Windows
    [macos] Entrée micro virtuelle. Un module HAL CoreAudio est requis sous macOS.
   *[linux] Crée une entrée micro DualSense dans PipeWire ou PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Micro Windows
    [macos] Micro Mac
   *[linux] Micro système
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Contrôler le micro Windows avec le bouton de la manette
   *[linux] Contrôler le micro système avec le bouton de la manette
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Coupe ou réactive le micro Windows par défaut et synchronise sa LED orange. Désactive la réaffectation du bouton de coupure.
    [macos] Coupe ou réactive le micro CoreAudio par défaut et synchronise sa LED orange. Désactive la réaffectation du bouton de coupure.
   *[linux] Coupe ou réactive le micro PipeWire ou PulseAudio par défaut et synchronise sa LED orange. Désactive la réaffectation du bouton de coupure.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Le bouton de coupure contrôle le micro Windows. Désactivez « Contrôler le micro Windows avec le bouton de la manette » pour modifier son affectation ou son raccourci.
   *[linux] Le bouton de coupure contrôle le micro système. Désactivez « Contrôler le micro système avec le bouton de la manette » pour modifier son affectation ou son raccourci.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Appuyez sur une touche… (Échap pour annuler)
   *[linux] Appuyez sur une touche dans cette fenêtre… (Échap pour annuler)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Appuyez sur la touche de cette étape… (Échap pour annuler)
   *[linux] Appuyez sur la touche de cette étape dans cette fenêtre… (Échap pour annuler)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Affiche la charge actuelle dans une icône distincte tant qu’une manette est connectée. Épinglez l’icône une fois pour qu’elle se masque automatiquement à la déconnexion.
    [macos] Affiche la charge actuelle dans une icône de la barre des menus tant qu’une manette est connectée.
   *[linux] Affiche la charge actuelle dans une icône de la zone de notification tant qu’une manette est connectée.
}

platform-run-at-startup-title = { $os ->
    [windows] Démarrer avec Windows
   *[linux] Ouvrir à la connexion
}

platform-run-at-startup-desc = { $os ->
    [windows] Lance automatiquement DSMaster à l’ouverture d’une session Windows
    [macos] Lance automatiquement DSMaster à l’ouverture d’une session macOS
   *[linux] Lance automatiquement DSMaster à l’ouverture d’une session
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Erreur du registre de démarrage
    [macos] Erreur de l’élément d’ouverture
   *[linux] Erreur de démarrage automatique
}

platform-drivers-card-title = { $os ->
    [windows] Pilotes système
   *[linux] Autorisations système
}

platform-settings-subtitle = { $os ->
    [windows] Démarrage, notifications, intégrations, pilotes système et configuration locale
   *[linux] Démarrage, notifications, intégrations, autorisations système et configuration locale
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Accessibilité
   *[linux] Manettes virtuelles
}

platform-vigem-row-desc = { $os ->
    [windows] Émule des manettes Xbox 360 et DualShock 4 virtuelles
    [macos] Requise pour envoyer des commandes de souris, de clavier et des touches multimédias depuis la manette
   *[linux] Permet d’émuler une manette Xbox 360, une souris et un clavier
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Surveillance de l’entrée
   *[linux] Accès à la manette
}

platform-hidhide-row-desc = { $os ->
    [windows] Masque la DualSense physique pour éviter les entrées en double
    [macos] Requise pour lire les entrées de la DualSense en USB et en Bluetooth
   *[linux] Autorise DSMaster à lire les entrées de la DualSense et à masquer la manette aux jeux pour éviter les entrées en double
}

platform-hidhide-row-desc-arm64 = Masque la DualSense physique pour éviter les entrées en double · Installation manuelle sur ARM64 (ouvre le guide)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Manettes virtuelles et masquage
   *[linux] DualSense virtuelle
}

platform-vds-row-desc = { $os ->
    [windows] Hôte USB virtuel pour l’émulation DualSense. Utilisez la connexion directe avec les systèmes anti-triche stricts.
    [macos] macOS ne prend pas en charge l’émulation Xbox 360, DS4 ou DualSense ni le masquage de la manette. Utilisez la connexion directe.
   *[linux] Permet d’émuler une DualShock 4 ou une DualSense. Utilisez la connexion directe avec les systèmes anti-triche stricts.
}

platform-driver-install-button = { $os ->
    [windows] Installer
    [macos] Ouvrir Réglages Système
   *[linux] Configurer les autorisations
}

platform-driver-status-ok = { $os ->
    [windows] Installé
    [macos] Accordée
   *[linux] Prêt
}

platform-driver-status-missing = { $os ->
    [windows] Manquant
    [macos] Non accordée
   *[linux] Accès indisponible
}

platform-driver-phase-downloading = { $os ->
    [windows] Téléchargement…
    [macos] Ouverture…
   *[linux] Préparation…
}

platform-driver-phase-running = { $os ->
    [windows] Installation…
    [macos] Ouverture…
   *[linux] Autorisation…
}

platform-drivers-missing-hint = { $os ->
    [windows] Cliquez sur Installer à côté d’un pilote manquant pour lancer le programme d’installation officiel
    [macos] Ouvrez Réglages Système et accordez les autorisations Surveillance de l’entrée et Accessibilité à DSMaster
   *[linux] Configurez les autorisations pour donner à DSMaster accès à la manette. Votre mot de passe vous sera demandé une fois.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] État des pilotes actualisé
   *[linux] État des autorisations actualisé
}

platform-custom-popup-desc = { $os ->
    [windows] Utilise la notification flottante de DSMaster à la place des notifications Windows
    [macos] Affiche les notifications d’état de la manette avec un son facultatif
   *[linux] Utilise la notification flottante de DSMaster à la place des notifications du bureau
}

platform-driver-install-started = { $os ->
    [windows] Téléchargement du programme d’installation de { $name }…
    [macos] Ouverture de Réglages Système…
   *[linux] Préparation des autorisations du périphérique…
}

platform-driver-install-running = { $os ->
    [windows] Exécution du programme d’installation de { $name }…
    [macos] Ouverture de Confidentialité et sécurité dans Réglages Système…
   *[linux] En attente de votre mot de passe…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } est installé. Redémarrez DSMaster pour activer Xbox 360 et DS4.
    [macos] Réglages Système est ouvert. Accordez l’autorisation et redémarrez DSMaster si le système le demande.
   *[linux] Les autorisations sont prêtes. Reconnectez la manette pour les appliquer.
}

platform-driver-installed = { $os ->
    [windows] { $name } est installé
    [macos] Réglages Système est ouvert. Accordez l’autorisation et redémarrez DSMaster si le système le demande.
   *[linux] Les autorisations sont prêtes. Reconnectez la manette pour les appliquer.
}

platform-driver-install-incomplete = { $os ->
    [windows] Le programme d’installation de { $name } s’est fermé. Cliquez sur Vérifier à nouveau ou redémarrez si le système le demande.
    [macos] Réglages Système est ouvert. Accordez à DSMaster les autorisations Surveillance de l’entrée et Accessibilité.
   *[linux] La configuration est terminée, mais l’accès est encore inactif. Reconnectez la manette ou rouvrez la session, puis cliquez sur Vérifier à nouveau.
}

platform-driver-install-failed = { $os ->
    [windows] Échec de l’installation de { $name } : { $err }
   *[linux] Échec de la configuration des autorisations : { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Téléchargement du programme d’installation officiel de { $name }…
    [macos] Ouverture de Réglages Système…
   *[linux] Préparation de la configuration des autorisations…
}

platform-driver-footer-running = { $os ->
    [windows] Terminez l’installation de { $name } pour continuer
    [macos] Autorisez DSMaster dans Réglages Système → Confidentialité et sécurité
   *[linux] Saisissez votre mot de passe dans la boîte de dialogue pour terminer
}

action-select = Sélectionner…
notice-tray-unavailable-minimized = Aucune zone de notification détectée. La fenêtre a été réduite.
notice-reset-to-default = Valeur par défaut rétablie
