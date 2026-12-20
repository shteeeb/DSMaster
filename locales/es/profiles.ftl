# Perfiles, juegos vinculados e importación de DSX

profiles-title = Perfiles
profiles-subtitle = Guarda ajustes para cada juego y aplícalos automáticamente al pasar a su ventana
profiles-auto-switch = Cambio automático
profiles-import-dsx = Importar de DSX
profiles-new = Nuevo perfil

profiles-moved-game = { $exe } se movió desde «{ $from }»
profiles-link-game-prompt = Vincular juego
profiles-clipboard-empty = El portapapeles no contiene texto para importar
profiles-clipboard-invalid = El portapapeles no contiene un perfil TOML válido de DSMaster
profiles-imported-default-name = Importado
profiles-imported-notice = Se importó el perfil «{ $name }»
profiles-dsx-not-installed = DSX no está instalado en ninguna biblioteca de Steam
profiles-dsx-none-found = No se encontraron perfiles de DSX
profiles-dsx-imported = { $count ->
    [one] Se importó 1 perfil de DSX
   *[other] Se importaron { $count } perfiles de DSX
}
profiles-copied-toml = «{ $name }» se copió al portapapeles
profiles-export-failed = Error al exportar: { $err }

profiles-no-games = Sin juegos
profiles-games-count = { $count ->
    [one] 1 juego
   *[other] { $count } juegos
}
profiles-default-buttons = Botones predeterminados
profiles-remapped-buttons = { $count ->
    [one] 1 botón reasignado
   *[other] { $count } botones reasignados
}
profiles-summary = { $emu } · Curva: { $curve } · { $remapped }
profiles-active-badge = Perfil activo
profiles-activate = Activar

profiles-controllers-title = Mandos
profiles-controllers-desc = Un mando fijado conserva este perfil aunque los juegos cambien el de los demás.
profiles-unpin-tip = Desfijar para seguir el perfil activo
profiles-following-active = Usa el activo
profiles-use-here = Usar aquí

profiles-games-title = Juegos
profiles-add-game = Añadir juego
profiles-games-desc-on = Este perfil se activa al pasar a la ventana de uno de estos juegos.
profiles-games-desc-off = El cambio automático está desactivado. Estos juegos no cambiarán el perfil.
profiles-games-empty = Aún no hay juegos vinculados.
profiles-picker-running = EN EJECUCIÓN
profiles-picker-recent = USADOS RECIENTEMENTE
profiles-picker-empty = Abre el juego una vez para que aparezca aquí.
profiles-browse-exe = Buscar el archivo .exe de un juego…

profiles-duplicate = Duplicar
profiles-copy-toml = Copiar como TOML
profiles-reset-settings = Restablecer ajustes
profiles-delete-confirm-msg = ¿Eliminar «{ $name }»? Esta acción es irreversible.
profiles-delete-confirm-btn = Confirmar eliminación

profiles-numbered-name = Perfil { $number }
