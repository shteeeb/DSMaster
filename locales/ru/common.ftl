app-name = DSMaster

action-cancel = Отмена
action-save = Сохранить
action-close = Закрыть
action-apply = Применить
action-reset = Сбросить
action-delete = Удалить
action-remove = Убрать
action-add = Добавить
action-browse = Обзор
action-open = Открыть
action-copy = Копировать
action-copied = Скопировано
action-done = Готово
action-confirm = Подтвердить
action-enable = Включить
action-disable = Выключить
action-refresh = Обновить
action-retry = Повторить
action-dismiss = Скрыть
action-dismiss-esc = Скрыть (Esc)
action-disconnect = Отключить
action-later = Позже
action-not-now = Не сейчас
action-import = Импортировать

state-on = Вкл.
state-off = Выкл.
state-enabled = Включено
state-disabled = Выключено
state-auto = Авто
state-none = Нет
state-default = По умолчанию
state-active = Активно
state-ready = Готово
state-idle = Ожидание
state-connected = Подключено
state-disconnected = Отключено
state-unknown = Неизвестно
state-charging = Заряжается

emu-passthrough = Прямое подключение
emu-off = Выкл.
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Звук по Bluetooth
audio-route-bt-haptics = Тактильная отдача по Bluetooth
audio-route-headset = Гарнитура
audio-route-usb = Звук по USB
audio-route-idle = Ожидание

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 не найден. Установите vadimgrn/usbip-win2 для работы виртуального DualSense.
    [macos] Эмуляция DualSense недоступна в macOS. Используйте прямое подключение.
   *[linux] Для эмуляции DualShock 4 или DualSense настройте виртуальный DualSense в разделе «Настройки → Системные разрешения».
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus не найден. Установите Nefarius ViGEmBus.
    [macos] Эмуляция геймпадов недоступна в macOS. Используйте прямое подключение.
   *[linux] Для эмуляции геймпада Xbox 360 настройте виртуальные геймпады в разделе «Настройки → Системные разрешения».
}

platform-vds-tooltip-ready = { $os ->
    [windows] Эмуляция виртуального USB-геймпада DualSense через usbip-win2
   *[linux] Эмуляция виртуального DualSense
}

platform-vds-tooltip-missing = { $os ->
    [windows] Необходимо вручную установить драйвер usbip-win2 (vadimgrn/usbip-win2)
    [macos] Недоступно в macOS. Используйте прямое подключение.
   *[linux] Требуется настройка разрешений. Откройте «Настройки → Системные разрешения».
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Драйвер HidHide не установлен
    [macos] Скрытие физического геймпада недоступно в macOS
   *[linux] Для скрытия геймпада настройте разрешения в разделе «Настройки → Системные разрешения».
}

platform-cloak-error-prefix = { $os ->
    [windows] Ошибка HidHide
   *[linux] Не удалось скрыть геймпад
}

platform-cloak-tooltip-on = { $os ->
    [windows] Физический DualSense скрыт через HidHide. Нажмите, чтобы снова показать его.
   *[linux] Физический DualSense скрыт от игр и приложений. Нажмите, чтобы снова показать его.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Скрыть физический DualSense через HidHide во избежание двойного ввода
    [macos] Скрытие физического DualSense недоступно в macOS
   *[linux] Скрыть физический DualSense от игр во избежание двойного ввода
}

platform-audio-device-card-title = { $os ->
    [windows] Звуковое устройство Windows (динамик и микрофон)
    [macos] Системное звуковое устройство (CoreAudio)
   *[linux] Системное звуковое устройство (PipeWire или PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Для регистрации виртуальных звуковых устройств Windows нужен драйвер usbip-win2.
    [macos] Для виртуальных системных звуковых устройств в macOS нужен модуль CoreAudio HAL.
   *[linux] Для создания звуковых устройств DualSense нужны разрешения на доступ к устройству.
}

platform-usb-mic-note = { $os ->
    [windows] При подключении по USB микрофон работает как обычный USB-микрофон. Выберите «DualSense Wireless Controller» в настройках звука Windows или в приложении. Индикатор выше показывает сигнал Bluetooth-микрофона.
    [macos] При подключении по USB выберите «DualSense Wireless Controller» в разделе «Системные настройки → Звук» или в приложении.
   *[linux] Чтобы использовать микрофон геймпада по USB, выберите «DualSense Wireless Controller» в настройках звука или в приложении.
}

platform-open-driver-settings = { $os ->
    [windows] Открыть настройки драйверов
   *[linux] Открыть настройки разрешений
}

platform-audio-cloak-warning = { $os ->
    [windows] Скройте геймпад через HidHide и включите виртуальный геймпад, чтобы пользоваться Bluetooth-микрофоном без ложных нажатий в Steam.
    [macos] Подключите DualSense по USB, чтобы выбрать его микрофон в настройках звука macOS.
   *[linux] Скройте физический геймпад и включите виртуальный, чтобы пользоваться Bluetooth-микрофоном без двойного ввода в играх. Steam Input может по-прежнему видеть геймпад.
}

platform-audio-speaker-desc = { $os ->
    [windows] Регистрирует выход динамика в настройках звука Windows
    [macos] Виртуальный выход динамика. В macOS необходим модуль CoreAudio HAL.
   *[linux] Создаёт выход динамика DualSense в PipeWire или PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Регистрирует вход микрофона в настройках звука Windows
    [macos] Виртуальный вход микрофона. В macOS необходим модуль CoreAudio HAL.
   *[linux] Создаёт вход микрофона DualSense в PipeWire или PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Микрофон Windows
    [macos] Микрофон Mac
   *[linux] Системный микрофон
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Кнопка микрофона управляет микрофоном Windows
   *[linux] Кнопка микрофона управляет системным микрофоном
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Переключает микрофон Windows по умолчанию и синхронизирует оранжевый индикатор. Отключает переназначение кнопки микрофона.
    [macos] Переключает микрофон CoreAudio по умолчанию и синхронизирует оранжевый индикатор. Отключает переназначение кнопки микрофона.
   *[linux] Переключает микрофон PipeWire или PulseAudio по умолчанию и синхронизирует оранжевый индикатор. Отключает переназначение кнопки микрофона.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Кнопка микрофона управляет микрофоном Windows. Выключите настройку выше, чтобы изменить назначение или сочетание клавиш.
   *[linux] Кнопка микрофона управляет системным микрофоном. Выключите настройку выше, чтобы изменить назначение или сочетание клавиш.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Нажмите любую клавишу… (Esc — отмена)
   *[linux] Нажмите любую клавишу в этом окне… (Esc — отмена)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Нажмите клавишу для этого шага… (Esc — отмена)
   *[linux] Нажмите клавишу для этого шага в данном окне… (Esc — отмена)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Показывает заряд отдельным значком в области уведомлений при подключённом геймпаде. Закрепите значок один раз, чтобы он автоматически скрывался при отключении.
    [macos] Показывает заряд отдельным значком в строке меню при подключённом геймпаде.
   *[linux] Показывает заряд отдельным значком в области уведомлений при подключённом геймпаде.
}

platform-run-at-startup-title = { $os ->
    [windows] Запускать вместе с Windows
   *[linux] Запускать при входе
}

platform-run-at-startup-desc = { $os ->
    [windows] Автоматически запускать DSMaster при входе в Windows
    [macos] Автоматически запускать DSMaster при входе в macOS
   *[linux] Автоматически запускать DSMaster при входе в систему
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Ошибка реестра автозапуска
    [macos] Ошибка объекта входа
   *[linux] Ошибка автозапуска
}

platform-drivers-card-title = { $os ->
    [windows] Системные драйверы
   *[linux] Системные разрешения
}

platform-settings-subtitle = { $os ->
    [windows] Автозапуск, уведомления, интеграции, системные драйверы и локальная конфигурация
   *[linux] Автозапуск, уведомления, интеграции, системные разрешения и локальная конфигурация
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Универсальный доступ
   *[linux] Виртуальные геймпады
}

platform-vigem-row-desc = { $os ->
    [windows] Эмулирует виртуальные геймпады Xbox 360 и DualShock 4
    [macos] Необходимо для отправки команд мыши, клавиатуры и мультимедиа с геймпада
   *[linux] Позволяет эмулировать геймпад Xbox 360, мышь и клавиатуру
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Мониторинг ввода
   *[linux] Доступ к геймпаду
}

platform-hidhide-row-desc = { $os ->
    [windows] Скрывает физический DualSense, чтобы избежать двойного ввода
    [macos] Необходимо для чтения данных DualSense по USB и Bluetooth
   *[linux] Даёт DSMaster возможность читать данные DualSense и скрывать его от игр, чтобы избежать двойного ввода
}

platform-hidhide-row-desc-arm64 = Скрывает физический DualSense во избежание двойного ввода · Ручная установка ARM64 (открывает руководство)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Виртуальные геймпады и скрытие
   *[linux] Виртуальный DualSense
}

platform-vds-row-desc = { $os ->
    [windows] Виртуальный USB-хост для эмуляции DualSense · При строгой защите от читов используйте прямое подключение
    [macos] В macOS недоступны эмуляция Xbox 360, DS4 и DualSense и скрытие геймпада. Используйте прямое подключение.
   *[linux] Позволяет эмулировать DualShock 4 или DualSense · При строгой защите от читов используйте прямое подключение
}

platform-driver-install-button = { $os ->
    [windows] Установить
    [macos] Открыть «Системные настройки»
   *[linux] Настроить разрешения
}

platform-driver-status-ok = { $os ->
    [windows] Установлен
    [macos] Предоставлено
   *[linux] Готово
}

platform-driver-status-missing = { $os ->
    [windows] Не установлен
    [macos] Не предоставлено
   *[linux] Нет доступа
}

platform-driver-phase-downloading = { $os ->
    [windows] Загрузка…
    [macos] Открытие…
   *[linux] Подготовка…
}

platform-driver-phase-running = { $os ->
    [windows] Установка…
    [macos] Открытие…
   *[linux] Авторизация…
}

platform-drivers-missing-hint = { $os ->
    [windows] Нажмите «Установить» рядом с недостающим драйвером, чтобы запустить официальный установщик
    [macos] Откройте «Системные настройки» и предоставьте DSMaster доступ к функциям «Мониторинг ввода» и «Универсальный доступ»
   *[linux] Настройте разрешения, чтобы дать DSMaster доступ к геймпаду. Пароль потребуется один раз.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Состояние драйверов обновлено
   *[linux] Состояние разрешений обновлено
}

platform-custom-popup-desc = { $os ->
    [windows] Показывать всплывающее окно DSMaster вместо стандартных уведомлений Windows
    [macos] Показывать уведомления о геймпаде со звуком по выбору
   *[linux] Показывать всплывающее окно DSMaster вместо стандартных уведомлений рабочего стола
}

platform-driver-install-started = { $os ->
    [windows] Загружается установщик { $name }…
    [macos] Открываются системные настройки…
   *[linux] Подготовка настройки разрешений устройства…
}

platform-driver-install-running = { $os ->
    [windows] Запускается установщик { $name }…
    [macos] Открывается раздел «Конфиденциальность и безопасность»…
   *[linux] Ожидание вашего пароля…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } установлен. Перезапустите DSMaster для активации Xbox 360 и DS4.
    [macos] Системные настройки открыты. Предоставьте разрешение и перезапустите DSMaster, если потребуется.
   *[linux] Разрешения настроены. Переподключите геймпад, чтобы применить их.
}

platform-driver-installed = { $os ->
    [windows] { $name } установлен
    [macos] Системные настройки открыты. Предоставьте разрешение и перезапустите DSMaster, если потребуется.
   *[linux] Разрешения настроены. Переподключите геймпад, чтобы применить их.
}

platform-driver-install-incomplete = { $os ->
    [windows] Установщик { $name } закрылся. Проверьте состояние снова или перезагрузите компьютер по запросу.
    [macos] Системные настройки открыты. Разрешите DSMaster мониторинг ввода и универсальный доступ.
   *[linux] Настройка завершена, но доступ ещё не активен. Переподключите геймпад или войдите в систему заново, затем проверьте разрешения ещё раз.
}

platform-driver-install-failed = { $os ->
    [windows] Не удалось установить { $name }: { $err }
   *[linux] Не удалось настроить разрешения: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Загружается официальный установщик { $name }…
    [macos] Открываются системные настройки…
   *[linux] Подготовка настройки разрешений…
}

platform-driver-footer-running = { $os ->
    [windows] Для продолжения завершите установку { $name }
    [macos] Разрешите DSMaster доступ в разделе «Системные настройки → Конфиденциальность и безопасность»
   *[linux] Для завершения настройки введите пароль при запросе
}

action-select = Выбрать…
notice-tray-unavailable-minimized = Область уведомлений не найдена. Окно свёрнуто.
notice-reset-to-default = Восстановлено значение по умолчанию
