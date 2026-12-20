# Ajustes generales, permisos del sistema, integraciones y actualizaciones

settings-title = Ajustes

settings-tab-general = General
settings-tab-drivers = { $os ->
    [windows] Controladores
   *[linux] Permisos
}
settings-tab-integrations = Integraciones
settings-tab-updates = Actualizaciones y datos

settings-language-title = Idioma
settings-language-desc = Elige el idioma de la interfaz de DSMaster
settings-language-system = Predeterminado del sistema

enum-theme-dark = Oscuro
enum-theme-light = Claro
enum-theme-system = Sistema

enum-appear-auto-white = Automático (blanco)
enum-appear-auto-black = Automático (negro)
enum-appear-ds-white = DS blanco
enum-appear-ds-black = DS negro
enum-appear-edge-white = Edge blanco
enum-appear-edge-black = Edge negro

settings-appearance-title = Apariencia
settings-appearance-subtitle = Paleta de colores, color de realce, tema del sistema e imagen del mando en los avisos
settings-appearance-mode = Modo de apariencia
settings-appearance-mode-desc = Elige el modo oscuro, claro o el del sistema
settings-palette-title = Paleta de colores
settings-palette-desc = Cada tarjeta muestra cómo se verá DSMaster con esa paleta.
settings-accent-title = Color de realce
settings-accent-default-tip = Usa el color de realce de { $palette } ({ $accent })
settings-accent-lightbar = Barra luminosa
settings-accent-lightbar-tip = Usa el color de la barra luminosa del perfil activo con un contraste adecuado
settings-accent-desc-lightbar-active = Coincide con el color de la barra luminosa del perfil activo, con el contraste ajustado
settings-accent-desc-lightbar-fallback = Se usa el color de la paleta. Activa un color fijo o reactivo en Iluminación.
settings-accent-desc-default = Se usa el color de realce de la paleta activa
settings-accent-desc-custom = Se aplica a interruptores, deslizadores, pestañas activas e indicadores de foco
settings-popup-art-title = Imagen del mando en los avisos
settings-popup-art-desc = Detección automática de DualSense o Edge. Puedes elegir blanco, negro o un modelo concreto.
settings-reduce-motion-title = Reducir movimiento
settings-reduce-motion-desc = Desactiva las animaciones de controles, tarjetas y transiciones sutiles de la interfaz

settings-startup-title = Inicio y bandeja
settings-no-tray-title = No se detectó una bandeja del sistema
settings-no-tray-body = Al cerrar la ventana, DSMaster se cerrará.
settings-work-bg-title = Ejecutar en segundo plano
settings-work-bg-desc = Sigue ejecutando DSMaster en la bandeja al cerrar la ventana
settings-start-min-title = Iniciar minimizado
settings-start-min-desc = Inicia DSMaster en la bandeja del sistema sin mostrar la ventana
settings-sep-batt-title = Icono de batería independiente
settings-hide-to-tray = Ocultar en la bandeja

settings-drivers-recheck = Volver a comprobar
settings-drivers-finishing = Finalizando…
settings-drivers-refreshing = Actualizando el estado de { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Instalando el controlador
   *[linux] Configurando permisos
}
settings-drivers-action-rec = Acción recomendada
settings-drivers-not-supported = No compatible
settings-active-hw-title = Dispositivos activos
settings-active-hw-desc = Mandos detectados por USB o Bluetooth
settings-active-hw-none = No se detectó ningún mando
settings-active-hw-multi = { $count } conectados · { $model } ({ $transport })

settings-notif-title = Notificaciones
settings-notif-test = Probar aviso
settings-notif-desktop-title = Notificaciones de escritorio
settings-notif-desktop-desc = Muestra avisos cuando se conectan o desconectan mandos o cuando se agota su batería
settings-notif-custom-title = Avisos emergentes personalizados
settings-notif-sound-title = Sonido de aviso personalizado
settings-notif-sound-desc = Reproduce el sonido personalizado cuando aparece el aviso del mando
settings-notif-vol-label = Volumen del sonido de aviso
settings-notif-size-title = Tamaño del aviso personalizado
settings-notif-size-desc = Escala actual: { $scale } %
settings-notif-conn-title = Avisos de conexión y desconexión
settings-notif-conn-desc = Avisa cuando se conecta o desconecta un DualSense
settings-notif-low-title = Avisos de batería baja
settings-notif-low-desc = Avisa cuando la batería alcanza el umbral de batería baja

settings-integrations-title = Integraciones (CemuHook y mods de DSX)
settings-dsu-title = Servidor CemuHook / DSU
settings-dsu-desc = Envía datos calibrados del giroscopio y el acelerómetro, y datos del panel táctil, a emuladores (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Escuchando en 127.0.0.1:{ $port } · 1 cliente
   *[other] Escuchando en 127.0.0.1:{ $port } · { $clients } clientes
}
settings-starting-on-port = Iniciando en el puerto { $port }
settings-dsx-title = Servidor UDP para mods de DSX
settings-dsx-desc = Escucha en el puerto UDP de DSX (6969) para que los mods de juegos controlen los gatillos adaptativos y los LED
settings-dsx-state-active = Control por mod activo
settings-dsx-state-waiting = Esperando mods
settings-dsx-listening = Escuchando en 127.0.0.1:{ $port } · { $state } ({ $packets } paq.)
settings-dsx-reset-btn = Quitar el control por mod
settings-dsx-reset-notice = Se quitó el control por mod de DSX

settings-updates-title = Actualizaciones
settings-updates-checking = Buscando…
settings-updates-updating = Actualizando…
settings-updates-check-now = Buscar ahora
settings-updates-ready = DSMaster v{ $version } está listo
settings-updates-verified = Verificado con las sumas SHA-256 de GitHub Releases.
settings-updates-auto-title = Buscar actualizaciones al iniciar
settings-updates-auto-desc = Busca nuevas versiones de DSMaster en GitHub Releases en segundo plano
settings-updates-installed-title = Versión instalada
settings-updates-installed-desc = Fuente: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Configuración y datos
settings-config-subtitle = Los perfiles y ajustes de la aplicación se guardan localmente en formato TOML
settings-config-open-folder = Abrir carpeta de configuración
settings-config-open-failed = No se pudo abrir la carpeta: { $err }
settings-config-reload = Recargar desde el disco
settings-config-reloaded = Se recargó la configuración
settings-config-reset = Restablecer todos los ajustes
settings-config-reset-done = Se restauraron los ajustes predeterminados

updater-available-notice = Actualización disponible: v{ $version }
updater-up-to-date = Al día
updater-up-to-date-notice = DSMaster v{ $version } está al día
updater-downloading = Descargando DSMaster v{ $version }…
updater-verifying = Verificando la suma SHA-256 de la versión v{ $version }…
updater-extracting = Extrayendo DSMaster v{ $version }…
updater-failed = Error al actualizar: { $err }
updater-phase-downloading = Descargando…
updater-phase-verifying = Verificando…
updater-phase-extracting = Extrayendo…
updater-phase-restarting = Reiniciando…
updater-phase-failed = Error

updater-checking-releases = Buscando en GitHub Releases…
