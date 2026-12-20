profiles-title = Профили
profiles-subtitle = Настройки для каждой игры применяются автоматически при переходе в её окно
profiles-auto-switch = Автоматическая смена
profiles-import-dsx = Импорт из DSX
profiles-new = Новый профиль

profiles-moved-game = { $exe } перемещён из «{ $from }»
profiles-link-game-prompt = Привязать игру
profiles-clipboard-empty = В буфере обмена нет текста для импорта
profiles-clipboard-invalid = В буфере обмена нет корректного профиля DSMaster в формате TOML
profiles-imported-default-name = Импортировано
profiles-imported-notice = Импортирован профиль «{ $name }»
profiles-dsx-not-installed = DSX не установлен ни в одной библиотеке Steam
profiles-dsx-none-found = Профили DSX не найдены
profiles-dsx-imported = { $count ->
    [one] Импортирован { $count } профиль DSX
    [few] Импортировано { $count } профиля DSX
    [many] Импортировано { $count } профилей DSX
   *[other] Импортировано профилей DSX: { $count }
}
profiles-copied-toml = «{ $name }» скопирован в буфер обмена
profiles-export-failed = Не удалось экспортировать: { $err }

profiles-no-games = Нет игр
profiles-games-count = Игр: { $count }
profiles-default-buttons = Кнопки по умолчанию
profiles-remapped-buttons = { $count ->
    [one] Переназначена { $count } кнопка
    [few] Переназначено { $count } кнопки
    [many] Переназначено { $count } кнопок
   *[other] Переназначено кнопок: { $count }
}
profiles-summary = { $emu } · Кривая: { $curve } · { $remapped }
profiles-active-badge = Активный профиль
profiles-activate = Активировать

profiles-controllers-title = Геймпады
profiles-controllers-desc = Закреплённый геймпад продолжает использовать этот профиль, когда игра меняет профиль остальных геймпадов.
profiles-unpin-tip = Открепить и использовать активный профиль
profiles-following-active = Использует активный профиль
profiles-use-here = Использовать здесь

profiles-games-title = Игры
profiles-add-game = Добавить игру
profiles-games-desc-on = Этот профиль активируется при переходе в окно одной из этих игр.
profiles-games-desc-off = Автоматическая смена выключена. Эти игры не будут менять профиль.
profiles-games-empty = Игры пока не привязаны.
profiles-picker-running = ЗАПУЩЕННЫЕ
profiles-picker-recent = НЕДАВНИЕ
profiles-picker-empty = Запустите игру один раз, чтобы она появилась здесь.
profiles-browse-exe = Выбрать .exe-файл игры…

profiles-duplicate = Дублировать
profiles-copy-toml = Копировать как TOML
profiles-reset-settings = Сбросить настройки
profiles-delete-confirm-msg = Удалить «{ $name }»? Это действие необратимо.
profiles-delete-confirm-btn = Подтвердить удаление

profiles-numbered-name = Профиль { $number }
