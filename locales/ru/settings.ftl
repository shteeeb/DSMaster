settings-title = Настройки

settings-tab-general = Основные
settings-tab-drivers = { $os ->
    [windows] Драйверы
   *[linux] Разрешения
}
settings-tab-integrations = Интеграции
settings-tab-updates = Обновления и данные

settings-language-title = Язык
settings-language-desc = Выберите язык интерфейса DSMaster
settings-language-system = Язык системы

enum-theme-dark = Тёмная
enum-theme-light = Светлая
enum-theme-system = Системная

enum-appear-auto-white = Авто (белый)
enum-appear-auto-black = Авто (чёрный)
enum-appear-ds-white = DS белый
enum-appear-ds-black = DS чёрный
enum-appear-edge-white = Edge белый
enum-appear-edge-black = Edge чёрный

settings-appearance-title = Внешний вид
settings-appearance-subtitle = Цветовая палитра, акцент, тема системы и изображение геймпада в уведомлениях
settings-appearance-mode = Режим оформления
settings-appearance-mode-desc = Выберите тёмную, светлую или системную тему
settings-palette-title = Цветовая палитра
settings-palette-desc = Каждая карточка показывает, как выглядит DSMaster с соответствующей палитрой.
settings-accent-title = Акцентный цвет
settings-accent-default-tip = Использовать акцентный цвет палитры { $palette } ({ $accent })
settings-accent-lightbar = Световая панель
settings-accent-lightbar-tip = Использует цвет световой панели активного профиля с поправкой на контраст
settings-accent-desc-lightbar-active = Используется цвет световой панели активного профиля с поправкой на контраст
settings-accent-desc-lightbar-fallback = Используется стандартный цвет палитры. Включите постоянную или реактивную подсветку в разделе «Подсветка».
settings-accent-desc-default = Используется акцентный цвет активной палитры
settings-accent-desc-custom = Применяется к переключателям, ползункам, активным вкладкам и рамкам фокуса
settings-popup-art-title = Изображение геймпада в уведомлениях
settings-popup-art-desc = DualSense или Edge определяются автоматически. Можно вручную выбрать белый, чёрный или нужную модель.
settings-reduce-motion-title = Уменьшить анимацию
settings-reduce-motion-desc = Отключает анимации элементов управления, последовательное появление карточек и мелкие переходы

settings-startup-title = Запуск и область уведомлений
settings-no-tray-title = Область уведомлений не найдена
settings-no-tray-body = При закрытии окна приложение DSMaster завершит работу.
settings-work-bg-title = Работать в фоне
settings-work-bg-desc = Продолжает работу в области уведомлений после закрытия окна
settings-start-min-title = Запускать свёрнутым
settings-start-min-desc = Запускается в области уведомлений без открытия окна
settings-sep-batt-title = Отдельный значок заряда
settings-hide-to-tray = Свернуть в область уведомлений

settings-drivers-recheck = Проверить снова
settings-drivers-finishing = Завершение…
settings-drivers-refreshing = Обновление состояния { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Установка драйвера
   *[linux] Настройка разрешений
}
settings-drivers-action-rec = Рекомендуется действие
settings-drivers-not-supported = Не поддерживается
settings-active-hw-title = Активные устройства
settings-active-hw-desc = Геймпады, обнаруженные по USB или Bluetooth
settings-active-hw-none = Геймпады не обнаружены
settings-active-hw-multi = Подключено: { $count } · { $model } ({ $transport })

settings-notif-title = Уведомления
settings-notif-test = Проверить всплывающее окно
settings-notif-desktop-title = Системные уведомления
settings-notif-desktop-desc = Показывает уведомления при подключении, отключении и низком заряде геймпадов
settings-notif-custom-title = Пользовательские всплывающие уведомления
settings-notif-sound-title = Пользовательский звук уведомления
settings-notif-sound-desc = Воспроизводит выбранный звук при показе уведомления о геймпаде
settings-notif-vol-label = Громкость звука уведомления
settings-notif-size-title = Размер всплывающего уведомления
settings-notif-size-desc = Текущий масштаб: { $scale } %
settings-notif-conn-title = Уведомления о подключении и отключении
settings-notif-conn-desc = Уведомляет о подключении или отключении DualSense
settings-notif-low-title = Уведомления о низком заряде
settings-notif-low-desc = Предупреждает, когда заряд опускается до заданного уровня

settings-integrations-title = Интеграции (CemuHook и моды DSX)
settings-dsu-title = Сервер CemuHook / DSU
settings-dsu-desc = Отправляет калиброванные данные гироскопа и акселерометра и данные тачпада в эмуляторы (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Приём на 127.0.0.1:{ $port } · 1 клиент
   *[other] Приём на 127.0.0.1:{ $port } · Клиентов: { $clients }
}
settings-starting-on-port = Запуск на порту { $port }
settings-dsx-title = Сервер UDP для модов DSX
settings-dsx-desc = Принимает данные на UDP-порту DSX (6969), чтобы моды управляли адаптивными триггерами и индикаторами
settings-dsx-state-active = Активно управление модом
settings-dsx-state-waiting = Ожидание модов
settings-dsx-listening = Приём на 127.0.0.1:{ $port } · { $state } (пакетов: { $packets })
settings-dsx-reset-btn = Сбросить управление модом
settings-dsx-reset-notice = Управление модом DSX сброшено

settings-updates-title = Обновления
settings-updates-checking = Проверка…
settings-updates-updating = Обновление…
settings-updates-check-now = Проверить сейчас
settings-updates-ready = Версия DSMaster v{ $version } готова
settings-updates-verified = Проверено по контрольным суммам SHA-256 из GitHub Releases.
settings-updates-auto-title = Проверять обновления при запуске
settings-updates-auto-desc = Ищет новые версии DSMaster на GitHub Releases в фоновом режиме
settings-updates-installed-title = Установленная версия
settings-updates-installed-desc = Источник: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Конфигурация и данные
settings-config-subtitle = Профили и настройки приложения хранятся локально в формате TOML
settings-config-open-folder = Открыть папку конфигурации
settings-config-open-failed = Не удалось открыть папку: { $err }
settings-config-reload = Перезагрузить с диска
settings-config-reloaded = Конфигурация перезагружена
settings-config-reset = Сбросить все настройки
settings-config-reset-done = Восстановлены настройки по умолчанию

updater-available-notice = Доступно обновление v{ $version }
updater-up-to-date = Актуальная версия
updater-up-to-date-notice = DSMaster v{ $version } — актуальная версия
updater-downloading = Загрузка DSMaster v{ $version }…
updater-verifying = Проверка контрольной суммы SHA-256 версии v{ $version }…
updater-extracting = Распаковка DSMaster v{ $version }…
updater-failed = Не удалось обновить: { $err }
updater-phase-downloading = Загрузка…
updater-phase-verifying = Проверка…
updater-phase-extracting = Распаковка…
updater-phase-restarting = Перезапуск…
updater-phase-failed = Ошибка

updater-checking-releases = Проверка GitHub Releases…
