app-name = DSMaster

action-cancel = Cancelar
action-save = Guardar
action-close = Cerrar
action-apply = Aplicar
action-reset = Restablecer
action-delete = Eliminar
action-remove = Quitar
action-add = Añadir
action-browse = Buscar
action-open = Abrir
action-copy = Copiar
action-copied = Copiado
action-done = Listo
action-confirm = Confirmar
action-enable = Activar
action-disable = Desactivar
action-refresh = Actualizar
action-retry = Reintentar
action-dismiss = Descartar
action-dismiss-esc = Descartar (Esc)
action-disconnect = Desconectar
action-later = Más tarde
action-not-now = Ahora no
action-import = Importar

state-on = Encendido
state-off = Apagado
state-enabled = Activado
state-disabled = Desactivado
state-auto = Automático
state-none = Ninguno
state-default = Predeterminado
state-active = Activo
state-ready = Listo
state-idle = Inactivo
state-connected = Conectado
state-disconnected = Desconectado
state-unknown = Desconocido
state-charging = Cargando

emu-passthrough = Conexión directa
emu-off = Desactivada
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Audio Bluetooth
audio-route-bt-haptics = Háptica Bluetooth
audio-route-headset = Auriculares con micrófono
audio-route-usb = Audio USB
audio-route-idle = Inactivo

platform-vds-missing-notice = { $os ->
    [windows] No se detectó usbip-win2. Instala vadimgrn/usbip-win2 para usar DualSense virtual.
    [macos] La emulación de DualSense no está disponible en macOS. Usa el modo de conexión directa.
   *[linux] Para emular un DualShock 4 o un DualSense, configura DualSense virtual en Ajustes → Permisos del sistema.
}

platform-vigem-missing-notice = { $os ->
    [windows] No se detectó ViGEmBus. Instala Nefarius ViGEmBus.
    [macos] La emulación de mandos no está disponible en macOS. Usa el modo de conexión directa.
   *[linux] Para emular un mando Xbox 360, configura Mandos virtuales en Ajustes → Permisos del sistema.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Emular un DualSense USB virtual mediante usbip-win2
   *[linux] Emular un DualSense virtual
}

platform-vds-tooltip-missing = { $os ->
    [windows] Requiere instalar el controlador usbip-win2 (vadimgrn/usbip-win2)
    [macos] No está disponible en macOS. Usa el modo de conexión directa.
   *[linux] Requiere permisos. Consulta Ajustes → Permisos del sistema.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] El controlador HidHide no está instalado
    [macos] macOS no permite ocultar el mando físico
   *[linux] Para ocultar el mando, configura los permisos en Ajustes → Permisos del sistema.
}

platform-cloak-error-prefix = { $os ->
    [windows] Error de HidHide
   *[linux] No se pudo ocultar el mando
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide está ocultando el DualSense físico. Haz clic para mostrarlo.
   *[linux] El DualSense físico está oculto a los juegos y aplicaciones. Haz clic para mostrarlo.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Oculta el DualSense físico con HidHide para evitar entradas duplicadas
    [macos] macOS no permite ocultar el DualSense físico
   *[linux] Oculta el DualSense físico a los juegos para evitar entradas duplicadas
}

platform-audio-device-card-title = { $os ->
    [windows] Dispositivo de audio de Windows (altavoz y micrófono)
    [macos] Dispositivo de audio del sistema (CoreAudio)
   *[linux] Dispositivo de audio del sistema (PipeWire o PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] El controlador usbip-win2 es necesario para registrar dispositivos de audio virtuales en Windows.
    [macos] Para crear dispositivos de audio virtuales en macOS hace falta un complemento HAL de CoreAudio.
   *[linux] Se necesitan permisos del dispositivo para crear los dispositivos de audio del DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] Si conectas el mando por USB, su micrófono funciona como un micrófono USB normal. Selecciona «DualSense Wireless Controller» como entrada en los ajustes de sonido de Windows o en tu aplicación. El medidor de arriba corresponde al micrófono Bluetooth.
    [macos] Para usar el micrófono del mando por USB, selecciona «DualSense Wireless Controller» como entrada en Ajustes del Sistema → Sonido o en tu aplicación.
   *[linux] Para usar el micrófono del mando por USB, selecciona «DualSense Wireless Controller» como entrada en los ajustes de sonido o en tu aplicación.
}

platform-open-driver-settings = { $os ->
    [windows] Abrir ajustes de controladores
   *[linux] Abrir ajustes de permisos
}

platform-audio-cloak-warning = { $os ->
    [windows] Oculta el mando con HidHide y activa un mando virtual para usar el micrófono Bluetooth sin provocar entradas fantasma en Steam.
    [macos] Conecta el DualSense por USB para seleccionar su micrófono en los ajustes de sonido de macOS.
   *[linux] Oculta el mando físico y activa uno virtual para usar el micrófono Bluetooth sin duplicar las entradas del juego. Steam Input podría seguir detectando el mando.
}

platform-audio-speaker-desc = { $os ->
    [windows] Registra una salida de altavoces en los ajustes de sonido de Windows
    [macos] Salida de altavoz virtual. Requiere un complemento HAL de CoreAudio en macOS.
   *[linux] Crea una salida de altavoz DualSense en PipeWire o PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Registra una entrada de micrófono en los ajustes de sonido de Windows
    [macos] Entrada de micrófono virtual. Requiere un complemento HAL de CoreAudio en macOS.
   *[linux] Crea una entrada de micrófono DualSense en PipeWire o PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Mic. de Windows
    [macos] Mic. de macOS
   *[linux] Mic. del sistema
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Controlar el micrófono de Windows con el botón del mando
   *[linux] Controlar el micrófono del sistema con el botón del mando
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Silencia o activa el micrófono predeterminado de Windows y sincroniza el LED naranja. Desactiva la reasignación del botón de silencio.
    [macos] Silencia o activa el micrófono predeterminado de CoreAudio y sincroniza el LED naranja. Desactiva la reasignación del botón de silencio.
   *[linux] Silencia o activa el micrófono predeterminado de PipeWire o PulseAudio y sincroniza el LED naranja. Desactiva la reasignación del botón de silencio.
}

platform-sys-mic-locked-info = { $os ->
    [windows] El botón de silencio controla el micrófono de Windows. Desactiva «Controlar el micrófono de Windows con el botón del mando» para cambiar su asignación o su atajo.
   *[linux] El botón de silencio controla el micrófono del sistema. Desactiva «Controlar el micrófono del sistema con el botón del mando» para cambiar su asignación o su atajo.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Pulsa cualquier tecla… (Esc para cancelar)
   *[linux] Pulsa cualquier tecla en esta ventana… (Esc para cancelar)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Pulsa la tecla de este paso… (Esc para cancelar)
   *[linux] Pulsa la tecla de este paso en esta ventana… (Esc para cancelar)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Muestra la carga actual en un icono independiente mientras haya un mando conectado. Fija el icono una vez para que se oculte al desconectar el mando.
    [macos] Muestra la carga actual en un icono de la barra de menús mientras haya un mando conectado.
   *[linux] Muestra la carga actual en un icono de la bandeja mientras haya un mando conectado.
}

platform-run-at-startup-title = { $os ->
    [windows] Iniciar con Windows
   *[linux] Iniciar al abrir sesión
}

platform-run-at-startup-desc = { $os ->
    [windows] Inicia DSMaster automáticamente al abrir sesión en Windows
    [macos] Inicia DSMaster automáticamente al abrir sesión en macOS
   *[linux] Inicia DSMaster automáticamente al abrir sesión
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Error en el registro de inicio
    [macos] Error del ítem de inicio de sesión
   *[linux] Error de inicio automático
}

platform-drivers-card-title = { $os ->
    [windows] Controladores del sistema
   *[linux] Permisos del sistema
}

platform-settings-subtitle = { $os ->
    [windows] Inicio de la aplicación, notificaciones, integraciones, controladores del sistema y configuración local
   *[linux] Inicio de la aplicación, notificaciones, integraciones, permisos del sistema y configuración local
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Accesibilidad
   *[linux] Mandos virtuales
}

platform-vigem-row-desc = { $os ->
    [windows] Emula mandos virtuales Xbox 360 y DualShock 4
    [macos] Se requiere para enviar entradas de ratón, teclado y teclas multimedia a partir de las reasignaciones del mando
   *[linux] Permite emular un mando Xbox 360, un ratón y un teclado
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Monitorización de entrada
   *[linux] Acceso al mando
}

platform-hidhide-row-desc = { $os ->
    [windows] Oculta el DualSense físico para evitar entradas duplicadas
    [macos] Se requiere para leer la entrada del DualSense por USB o Bluetooth
   *[linux] Permite que DSMaster lea la entrada del DualSense y oculte el mando a los juegos para evitar entradas duplicadas
}

platform-hidhide-row-desc-arm64 = Oculta el DualSense físico para evitar entradas duplicadas · Instalación manual en ARM64 (abre la guía)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Mandos virtuales y ocultación
   *[linux] DualSense virtual
}

platform-vds-row-desc = { $os ->
    [windows] Anfitrión USB virtual para emular DualSense. Usa la conexión directa con sistemas antitrampas estrictos.
    [macos] macOS no admite emular Xbox 360, DS4 o DualSense ni ocultar el mando. Usa la conexión directa.
   *[linux] Permite emular un DualShock 4 o DualSense. Usa la conexión directa con sistemas antitrampas estrictos.
}

platform-driver-install-button = { $os ->
    [windows] Instalar
    [macos] Abrir Ajustes del Sistema
   *[linux] Configurar permisos
}

platform-driver-status-ok = { $os ->
    [windows] Instalado
    [macos] Concedido
   *[linux] Listo
}

platform-driver-status-missing = { $os ->
    [windows] Sin instalar
    [macos] Sin conceder
   *[linux] Sin acceso
}

platform-driver-phase-downloading = { $os ->
    [windows] Descargando…
    [macos] Abriendo…
   *[linux] Preparando…
}

platform-driver-phase-running = { $os ->
    [windows] Instalando…
    [macos] Abriendo…
   *[linux] Solicitando autorización…
}

platform-drivers-missing-hint = { $os ->
    [windows] Pulsa «Instalar» junto al controlador que falte para ejecutar el instalador oficial
    [macos] Abre Ajustes del Sistema y concede a DSMaster los permisos de Monitorización de entrada y Accesibilidad
   *[linux] Configura los permisos para que DSMaster pueda acceder al mando. Se te pedirá la contraseña una vez.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Se actualizó el estado de los controladores
   *[linux] Se actualizó el estado de los permisos
}

platform-custom-popup-desc = { $os ->
    [windows] Usa el aviso flotante de DSMaster en lugar de las notificaciones de Windows
    [macos] Muestra avisos sobre el estado del mando con sonido opcional
   *[linux] Usa el aviso flotante de DSMaster en lugar de las notificaciones del escritorio
}

platform-driver-install-started = { $os ->
    [windows] Descargando el instalador de { $name }…
    [macos] Abriendo Ajustes del Sistema…
   *[linux] Preparando la configuración de permisos…
}

platform-driver-install-running = { $os ->
    [windows] Ejecutando el instalador de { $name }…
    [macos] Abriendo Privacidad y seguridad en Ajustes del Sistema…
   *[linux] Esperando tu contraseña…
}

platform-driver-installed-restart = { $os ->
    [windows] Se instaló { $name }. Reinicia DSMaster para activar Xbox 360 y DS4.
    [macos] Se abrió Ajustes del Sistema. Concede el permiso y reinicia DSMaster si el sistema te lo pide.
   *[linux] Los permisos están listos. Vuelve a conectar el mando para aplicarlos.
}

platform-driver-installed = { $os ->
    [windows] Se instaló { $name }
    [macos] Se abrió Ajustes del Sistema. Concede el permiso y reinicia DSMaster si el sistema te lo pide.
   *[linux] Los permisos están listos. Vuelve a conectar el mando para aplicarlos.
}

platform-driver-install-incomplete = { $os ->
    [windows] Se cerró el instalador de { $name }. Pulsa «Volver a comprobar» o reinicia el equipo si se te solicita.
    [macos] Se abrió Ajustes del Sistema. Concede a DSMaster los permisos de Monitorización de entrada y Accesibilidad.
   *[linux] La configuración terminó, pero el acceso aún no está activo. Vuelve a conectar el mando o cierra y abre sesión, y pulsa «Volver a comprobar».
}

platform-driver-install-failed = { $os ->
    [windows] No se pudo instalar { $name }: { $err }
   *[linux] No se pudieron configurar los permisos: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Descargando el instalador oficial de { $name }…
    [macos] Abriendo Ajustes del Sistema…
   *[linux] Preparando la configuración de permisos…
}

platform-driver-footer-running = { $os ->
    [windows] Completa la instalación de { $name } para continuar
    [macos] Habilita DSMaster en Ajustes del Sistema → Privacidad y seguridad
   *[linux] Introduce tu contraseña en el diálogo para terminar la configuración
}

action-select = Seleccionar…
notice-tray-unavailable-minimized = No se detectó la bandeja del sistema. Se minimizó la ventana.
notice-reset-to-default = Se restauró el valor predeterminado
