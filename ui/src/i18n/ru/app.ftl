# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The app's own text, in Russian. Every word the UI shows comes from these
# files. Sentence case for all labels.

app-name = Glyphkeel
# The window title names what the window shows.
window-title = Glyphkeel: { $context }

## Views

view-today = Сегодня
view-all-tasks = Все задачи
view-time-report = Отчёт о времени
view-gallery = Темы и компоненты

## Sidebar

sidebar-label = Рабочее пространство
sidebar-search = Поиск
sidebar-projects = Проекты
sidebar-new-project = Новый проект
sidebar-no-projects = Проектов пока нет
# The count beside a project in the sidebar: its open tasks, done, cancelled and trashed ones left out.
sidebar-project-open-tasks = { $count ->
    [one] { $count } открытая задача
    [few] { $count } открытые задачи
    [many] { $count } открытых задач
   *[other] { $count } открытой задачи
}
# The count beside a closed project row whose sub-projects are hidden: they are added in.
sidebar-project-open-tasks-with-subprojects = { $count ->
    [one] { $count } открытая задача, с подпроектами
    [few] { $count } открытые задачи, с подпроектами
    [many] { $count } открытых задач, с подпроектами
   *[other] { $count } открытой задачи, с подпроектами
}
sidebar-trash = Корзина
sidebar-preferences = Настройки
sidebar-resize = Ширина боковой панели

## Resize handles: the sidebar's edge, column edges in the list and the Gantt chart

resize-hint = Перетащите, чтобы изменить ширину; щелчок открывает меню, двойной щелчок сбрасывает ширину
resize-wider = Шире
resize-narrower = Уже
resize-reset = Сбросить ширину

## Header bar

header-new-task = Новая задача
header-main-menu = Главное меню
window-controls = Окно
window-minimize = Свернуть
window-maximize = Развернуть
window-close = Закрыть

## Content

content-label = Содержимое
empty-today = На сегодня ничего нет.
empty-all-tasks = Задач пока нет.

## Status bar

status-label = Состояние
status-tasks =
    { $count ->
        [0] Нет задач
        [1] Одна задача
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }
status-workspace = Локальное пространство
# The open workspace's name.
status-workspace-name = { $name }
status-workspace-unavailable = Пространство недоступно

## The workspace switcher, in the status bar

# The menu button's name for screen readers; $name is the open workspace.
workspace-menu = Рабочее пространство { $name }: переключиться на другое
workspace-new = Новое пространство…
workspace-rename = Переименовать это пространство…
workspace-new-title = Новое рабочее пространство
workspace-rename-title = Переименовать «{ $name }»
workspace-name = Название
workspace-create = Создать и открыть
workspace-rename-confirm = Переименовать
workspace-new-note = У рабочего пространства свои проекты, задачи и вики, отдельно от других. Оно откроется вместо текущего; командная строка и агенты тоже будут работать в нём.
workspace-rename-note = Сначала нужно остановить агентов и команды, работающие в этом пространстве.
workspace-opened = Открыто рабочее пространство «{ $name }».
workspace-renamed = Теперь рабочее пространство называется «{ $name }».

## Actions: their names in menus, tooltips and the shortcut sheet

action-palette = Найти или выполнить команду
action-new-task = Новая задача
action-toggle-sidebar = Показать или скрыть боковую панель
action-next-region = Перейти к следующей области
action-previous-region = Перейти к предыдущей области
action-undo = Отменить
action-redo = Повторить
action-backup = Создать резервную копию
action-import = Импорт…
action-export = Экспорт…
action-shortcuts = Сочетания клавиш
action-preferences = Настройки
action-lock = Заблокировать Glyphkeel
action-about = О программе Glyphkeel
action-close-window = Закрыть окно
action-quit = Выйти
action-today = Сегодня
action-all-tasks = Все задачи
action-time-report = Отчёт о времени
action-view-board = Показать проект как доску
action-view-list = Показать проект как список
action-view-calendar = Показать проект как календарь
action-previous-period = Предыдущий период
action-next-period = Следующий период
action-go-to-today = Перейти к сегодняшнему дню
action-view-gantt = Показать проект как диаграмму Ганта
action-view-wiki = Показать вики проекта
action-timer-toggle = Запустить или остановить таймер
action-gallery = Темы и компоненты
action-leave-gallery = Вернуться в приложение

## Preferences

preferences-title = Настройки
preferences-pages = Разделы настроек
preferences-page-appearance = Внешний вид
preferences-page-time = Время
preferences-page-notifications = Уведомления
preferences-page-workspace = Пространство
preferences-workspace = Рабочее пространство
preferences-workspace-name = Название
preferences-workspace-name-about = Название папки рабочего пространства.
preferences-workspace-location = Расположение
preferences-workspace-location-unknown = Показывается в настольном приложении
preferences-program-version = Версия программы
preferences-schema-version = Версия базы данных
preferences-zone-group = Часовой пояс
preferences-time-zone = Часовой пояс
preferences-time-zone-about = Всё время показывается в этом поясе; напоминания и «сегодня» тоже следуют ему. «Системный» — пояс компьютера.
preferences-time-zone-system = Системный
preferences-time-zone-system-named = Системный ({ $zone })
preferences-time-zone-offset = UTC{ $offset }
preferences-time-zone-list = Показать часовые пояса
preferences-time-zone-none = Подходящих часовых поясов нет.
preferences-calendar = Календарь
preferences-week-start = Первый день недели
preferences-week-start-about = Для календарей, отчёта о времени и «этой недели» в поиске.
preferences-working-time = Рабочее время
preferences-hours-per-day = Рабочих часов в день
preferences-hours-per-day-about = Длина дня в оценках и учтённом времени, например 2d.
preferences-days-per-week = Рабочих дней в неделю
preferences-days-per-week-about = Длина недели, например 1w.
preferences-timer = Таймер
work-kinds-title = Типы работы
work-kinds-about = Записи времени и таймер можно отметить типом работы, а отчёт о времени группирует по ним. Тип, который используется в записях, архивируется, а не удаляется.
work-kinds-name = Название: { $name }
work-kinds-entries =
    { $count ->
        [0] Нет записей
        [one] { $shown } запись
        [few] { $shown } записи
        [many] { $shown } записей
       *[other] { $shown } записи
    }
work-kinds-archived = В архиве
work-kinds-delete = Удалить: { $name }
work-kinds-deleted = Тип работы удалён: { $name }
work-kinds-new = Новый тип работы
work-kinds-add = Добавить
preferences-timer-reminder = Напоминать о запущенном таймере через
preferences-timer-reminder-about = Если таймер работает дольше этого времени, приходит напоминание. 0 — никогда не напоминать.
preferences-reminders = Напоминания
preferences-reminder-time = Напоминания о сроках в
preferences-reminder-time-about = Время суток, когда приходит напоминание о сроке, если у него нет своего.
preferences-notifications = Показывать напоминания как уведомления рабочего стола
preferences-notifications-about = Если выключено, напоминания сохраняются только в журнале приложения.
preferences-digest-notification = При запуске сообщать, что сделали агенты в ваше отсутствие
preferences-digest-notification-about = Одно уведомление при запуске приложения, если агенты что-то изменили с тех пор, как вы в последний раз закрыли сводку на экране «Сегодня».
preferences-background = Фоновый режим
preferences-run-in-background = Продолжать работу в фоне
preferences-run-in-background-about = После закрытия последнего окна Glyphkeel продолжает работать ради напоминаний и таймера, со значком в трее. «Выйти» завершает его.
preferences-autostart = Запускать при входе в систему
preferences-autostart-about = В фоновом режиме Glyphkeel запускается только со значком в трее, для напоминаний; иначе открывается его окно.
# On Windows.
preferences-autostart-windows = Запускать при входе в систему
preferences-autostart-windows-about = В фоновом режиме Glyphkeel запускается только со значком в области уведомлений, для напоминаний; иначе открывается его окно. Отключить автозапуск можно и в списке автозагрузки в параметрах Windows.
preferences-rendering = Отрисовка
preferences-safe-rendering = Безопасная отрисовка
preferences-safe-rendering-about = Отрисовка без видеокарты. Включите, если окна остаются пустыми, белыми или мерцают. Прокрутка становится менее плавной, а Glyphkeel использует больше памяти.
preferences-safe-rendering-on-next-start = Безопасная отрисовка включится при следующем запуске Glyphkeel.
preferences-safe-rendering-off-next-start = При следующем запуске Glyphkeel снова будет использовать видеокарту.
preferences-restart-now = Перезапустить
preferences-trash = Корзина
preferences-trash-days = Хранить объекты в корзине
preferences-files = Прикреплённые файлы
preferences-file-versions = Сколько версий файла хранить
preferences-file-versions-about = Новая версия перемещает в корзину самые старые сверх этого числа.
preferences-boards = Доски
preferences-done-cards = Недавно закрытые карточки в колонке «Готово»
preferences-done-cards-about = Колонка «Готово» показывает не больше стольких последних закрытых карточек, в пределах дней из параметров доски; «Показать старые» добавляет остальные. 0 — показывать все.
preferences-unit-cards =
    { $count ->
        [one] карточка
        [few] карточки
        [many] карточек
       *[other] карточки
    }
preferences-unit-versions =
    { $count ->
        [one] версия
        [few] версии
        [many] версий
       *[other] версии
    }
preferences-unit-hours =
    { $count ->
        [one] час
        [few] часа
        [many] часов
       *[other] часа
    }
preferences-unit-days =
    { $count ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    }
# The weekdays' names (weekday-monday…) come with the engine's messages.

## Toasts

toast-region = Уведомления
# After a status, type, label or project key was renamed, or a label deleted:
# the saved views whose queries named it were changed to match ($names is a
# list such as "Open bugs and This week").
views-rewritten = { $count ->
    [1] Сохранённое представление { $names } обновлено.
    [one] Сохранённые представления обновлены: { $names }.
    [few] Сохранённые представления обновлены: { $names }.
    [many] Сохранённые представления обновлены: { $names }.
   *[other] Сохранённые представления обновлены: { $names }.
}
toast-undo = Отменить
toast-settings-changed = Настройки изменены
# The app couldn't reach its workspace at all (not an error of an operation).
error-ipc = Не удалось связаться с рабочим пространством
# The same, where there is room for one line only; $detail is the system's own
# words, which may be in English.
error-ipc-detail = Не удалось связаться с рабочим пространством: { $detail }
# An error and what to do next, shown together on one line.
error-with-hint = { $message } { $hint }

## Shortcut sheet

shortcuts-title = Сочетания клавиш
shortcuts-close = Закрыть
shortcuts-none = Нет сочетания
shortcut-group-app = Приложение
shortcut-group-navigation = Навигация
shortcut-group-tasks = Задачи
shortcut-group-window = Окно
shortcut-group-screen = Этот экран
shortcut-group-task = В открытой задаче
task-key-edit = Изменить описание
task-key-status = Изменить статус
task-key-priority = Изменить приоритет
task-key-labels = Изменить метки
task-key-due = Изменить срок
task-key-submit = В описании или комментарии: сохранить или отправить
task-key-window = В другом месте панели: открыть задачу в отдельном окне
screen-key-wiki-edit = Редактировать страницу
screen-key-wiki-move-sibling = Переместить страницу вверх или вниз по дереву
screen-key-wiki-move-in = Вложить страницу в страницу выше
screen-key-wiki-move-out = Вынести страницу из родительской
screen-key-gantt-move = Сдвинуть полосу на день
screen-key-gantt-resize = Укоротить или удлинить полосу на день
screen-key-gantt-edit-start = Изменить дату начала
screen-key-gantt-edit-due = Изменить срок
screen-key-gantt-link = Связать с другой задачей
screen-key-gantt-zoom-in = Увеличить масштаб
screen-key-gantt-zoom-out = Уменьшить масштаб
screen-key-calendar-open-day = Перейти к задачам дня
screen-key-calendar-move-day = Сдвинуть задачу на день
screen-key-calendar-move-week = Сдвинуть задачу на неделю
screen-key-board-select = Переходить между карточками
screen-key-board-open = Открыть выбранную карточку
screen-key-board-pick-up = Взять карточку; стрелки перемещают её, Пробел отпускает, Esc отменяет
screen-key-board-trash = Переместить задачу в корзину
screen-key-board-menu = Открыть меню карточки
screen-key-list-move = Переходить между строками
screen-key-list-open = Открыть задачу
screen-key-list-select = Выбрать строку или снять выбор
screen-key-list-select-all = Выбрать всё
screen-key-list-clear = Снять выбор
screen-key-list-rename = Изменить название
screen-key-list-trash = Переместить выбранные задачи в корзину

## Key names in shortcut hints

key-ctrl = Ctrl
key-alt = Alt
key-shift = Shift
key-super = Super
# The Windows logo key, in shortcut hints on Windows.
key-windows = Win
key-escape = Esc
key-delete = Delete
key-enter = Enter
key-space = Пробел
key-left = ←
key-right = →
key-up = ↑
key-down = ↓
key-page-up = Page Up
key-page-down = Page Down
key-home = Home
key-end = End
key-menu = Menu

## Appearance

theme-light = Светлая
theme-dark = Тёмная
theme-slate = Сланец
theme-sand = Песок
theme-contrast = Контраст
theme-note-light = Нейтральная. Используется, когда рабочий стол светлый.
theme-note-dark = Нейтральная. Используется, когда рабочий стол тёмный.
theme-note-slate = Цветная тема: холодная сине-серая, тёмная.
theme-note-sand = Цветная тема: тёплая бумага, светлая.
theme-note-contrast = Доступность: чёткие границы, самый тёмный текст.
accent-blue = Синий
accent-teal = Бирюзовый
accent-green = Зелёный
accent-amber = Янтарный
accent-orange = Оранжевый
accent-red = Красный
accent-pink = Розовый
accent-purple = Фиолетовый
accent-slate = Сланцевый
density-regular = Обычная
density-compact = Компактная

## Start-up failures

startup-failed-title = Не удалось запустить Glyphkeel
startup-ipc-fallback = Окно не может связаться с приложением по собственному каналу и перешло на более медленный, по которому большие ответы не доходят. Канал блокирует политика безопасности приложения; проверьте источники подключений (connect) в этой политике.

## Views of a project

view-board = Доска
view-list = Список
view-gantt = Гант
view-calendar = Календарь
view-wiki = Вики
header-views = Представления проекта
header-more-views = Другие представления
# The project button in the header bar; it opens the project menu.
header-project-menu = { $name }: меню проекта

## Project tree and projects

sidebar-archived = Архив
project-menu = Проект
project-open = Открыть
project-new-subproject = Новый подпроект…
project-settings = Параметры проекта…
project-archive = В архив
project-unarchive = Вернуть из архива
project-move-to = Переместить в
# In the project menu's "Move to": make the project a top-level one.
project-move-top-level = Верхний уровень
project-new-title = Новый проект
project-new-subproject-title = Новый подпроект в { $parent }
project-create = Создать проект
project-name = Название
project-key = Ключ
project-key-change = Изменить…
project-key-new = Новый ключ
project-key-save = Изменить ключ
# $old is the key now. Task keys with it keep working after the change.
project-key-note = От 2 до 10 заглавных латинских букв и цифр, первой должна быть буква. Ключи вида { $old }-1 продолжат работать в ссылках, адресах, командной строке, у агентов и в запросах; сохранённые запросы перейдут на новый ключ.
project-key-old =
    { $count ->
        [1] Прежний ключ: { $keys }
        [one] Прежние ключи: { $keys }
        [few] Прежние ключи: { $keys }
        [many] Прежние ключи: { $keys }
       *[other] Прежние ключи: { $keys }
    }
project-colour = Цвет
project-icon = Значок
project-icon-circle = Круг
project-icon-folder = Папка
project-icon-star = Звезда
project-icon-bug = Жук
project-icon-rocket = Ракета
project-icon-book = Книга
project-icon-house = Дом
project-icon-briefcase = Портфель
project-icon-code = Код
project-icon-terminal = Терминал
project-icon-globe = Глобус
project-icon-heart = Сердце
project-icon-flag = Флаг
project-icon-zap = Молния
project-icon-target = Мишень
project-icon-lightbulb = Лампочка
project-icon-wrench = Гаечный ключ
project-icon-hammer = Молоток
project-icon-palette = Палитра
project-icon-music = Музыка
project-icon-camera = Фотоаппарат
project-icon-graduation-cap = Академическая шапочка
project-icon-shopping-cart = Корзина покупок
project-icon-wallet = Кошелёк
project-icon-chart-line = Линейный график
project-icon-calendar = Календарь
project-icon-users = Люди
project-icon-building = Здание
project-icon-plane = Самолёт
project-icon-leaf = Лист
project-icon-coffee = Кофе
project-icon-gamepad = Геймпад
project-icon-puzzle = Пазл
project-icon-shield = Щит
project-icon-flask-conical = Колба
project-icon-layers = Слои
project-icon-package = Посылка
project-icon-compass = Компас
project-icon-mountain = Гора
project-icon-sparkles = Искры
project-icon-database = База данных
project-description = Описание
project-modules = Разделы
project-state = Состояние
project-settings-title = { $name }: параметры
project-settings-general = Общие
project-settings-statuses = Статусы
project-settings-types = Типы задач
project-settings-labels = Метки
module-board = Доска
module-list = Список
module-gantt = Гант
module-wiki = Вики
module-time = Учёт времени
toast-project-changed = Проект изменён
toast-project-key-changed = Ключ проекта изменён
toast-project-archived = Проект перемещён в архив
toast-project-moved = Проект перемещён
dialog-cancel = Отмена
duplicates-title =
    { $count ->
        [1] Закрыть и дубликат?
        [one] Закрыть и { $count } дубликат?
        [few] Закрыть и { $count } дубликата?
        [many] Закрыть и { $count } дубликатов?
       *[other] Закрыть и { $count } дубликата?
    }
duplicates-body =
    { $count ->
        [1] { $key } отмечена как оригинал задачи { $keys }, которая ещё открыта.
        [one] { $key } отмечена как оригинал { $count } открытой задачи: { $keys }.
        [few] { $key } отмечена как оригинал { $count } открытых задач: { $keys }.
        [many] { $key } отмечена как оригинал { $count } открытых задач: { $keys }.
       *[other] { $key } отмечена как оригинал { $count } открытой задачи: { $keys }.
    }
duplicates-body-many =
    { $count ->
        [1] { $originals } отмечены как оригиналы задачи { $keys }, которая ещё открыта.
        [one] { $originals } отмечены как оригиналы { $count } открытой задачи: { $keys }.
        [few] { $originals } отмечены как оригиналы { $count } открытых задач: { $keys }.
        [many] { $originals } отмечены как оригиналы { $count } открытых задач: { $keys }.
       *[other] { $originals } отмечены как оригиналы { $count } открытой задачи: { $keys }.
    }
duplicates-close =
    { $count ->
        [1] Закрыть и его
        [one] Закрыть и их
        [few] Закрыть и их
        [many] Закрыть и их
       *[other] Закрыть и их
    }
duplicates-keep =
    { $count ->
        [1] Оставить открытым
        [one] Оставить открытыми
        [few] Оставить открытыми
        [many] Оставить открытыми
       *[other] Оставить открытыми
    }
settings-add = Добавить

status-name = Название
status-category = Категория
status-colour = Цвет
status-wip = Лимит WIP
status-wip-minimum = Минимум WIP
status-move-up = Переместить вверх
status-move-down = Переместить вниз
status-delete = Удалить статус
status-delete-title = Удалить статус { $name }
status-delete-move = Перенести задачи из статуса { $name } в
status-delete-target = Статус для его задач
status-delete-confirm = Удалить статус { $name }
status-add = Новый статус
category-todo = К выполнению
category-in_progress = В работе
category-done = Готово
category-cancelled = Отменено
type-name = Название
type-glyph = Форма
type-default = По умолчанию
type-delete = Удалить: { $name }
type-add = Новый тип задачи
glyph-task = Задача
glyph-bug = Ошибка
glyph-feature = Функция
glyph-milestone = Веха
glyph-epic = Эпик
glyph-story = История
label-name = Название
label-colour = Цвет
label-none = Меток пока нет.
label-delete = Удалить метку { $name }
label-delete-confirm = Удалить метку { $name } и снять её с задач
label-add = Новая метка
label-add-colour = Цвет новой метки

hue-red = Красный
hue-orange = Оранжевый
hue-yellow = Жёлтый
hue-green = Зелёный
hue-teal = Бирюзовый
hue-blue = Синий
hue-purple = Фиолетовый
hue-pink = Розовый
hue-grey = Серый

## Priorities

priority-none = Без приоритета
priority-low = Низкий
priority-normal = Обычный
priority-high = Высокий
priority-urgent = Срочный

## Board

board-label = Доска проекта { $name }
board-toolbar = Доска
board-summary =
    { $total ->
        [0] Нет задач
        [1] Одна задача · открытых: { $open }
        [one] { $total } задача · открытых: { $open }
        [few] { $total } задачи · открытых: { $open }
        [many] { $total } задач · открытых: { $open }
       *[other] { $total } задачи · открытых: { $open }
    }
board-summary-filtered = Задачи: { $shown } из { $total }
board-selected = Выбрана { $key }
board-filtered = Отфильтровано задач: { $shown } из { $total }
board-clear-filter = Сбросить фильтр
board-archived = Этот проект в архиве. Верните его из архива, чтобы изменять.
board-include-subprojects = С подпроектами
board-hidden =
    { $columns ->
        [one] { $columns } скрытая колонка
        [few] { $columns } скрытые колонки
        [many] { $columns } скрытых колонок
       *[other] { $columns } скрытой колонки
    } · { $tasks ->
        [one] { $tasks } задача
        [few] { $tasks } задачи
        [many] { $tasks } задач
       *[other] { $tasks } задачи
    }
board-hidden-label = { board-hidden }. Показать скрытые колонки
board-show-column = { $name } ({ $count })
board-reset-layout = Вернуть раскладку проекта
board-sort-label = Сортировка: { $mode }
board-options = Параметры доски: поля карточек, размер карточек, цвета, обложки, закрытые карточки
board-card-fields = Поля карточки
board-card-size = Карточки
board-hide-done = Скрывать закрытые карточки через
board-hide-done-never = Никогда
board-hide-done-days =
    { $days ->
        [one] { $days } день
        [few] { $days } дня
        [many] { $days } дней
       *[other] { $days } дня
    }
card-field-labels = Метки
card-field-due = Срок
card-field-checklist = Чек-лист
card-field-subtasks = Подзадачи
card-field-start = Дата начала
card-field-estimate = Оценка
card-field-days_in_column = Дней в колонке
card-size-regular = Обычные
card-size-compact = Компактные
board-card-colour = Цвет карточек
card-colour-none = Без цвета
card-colour-type = По типу
card-colour-priority = По приоритету
card-colour-label = По метке
card-colour-query = По правилам
card-colour-edit-rules = Изменить правила цвета…
board-covers = Обложки
covers-off = Без обложек
covers-chosen = Выбранные изображения
covers-first_image = Выбранное или первое изображение
card-edge-type = Цвет: тип { $name }
card-edge-priority = Цвет: приоритет { $priority }
card-edge-label = Цвет: метка { $name }
card-edge-rule = Цвет: правило { $name }
colour-rules-title = Правила цвета карточек
colour-rules-intro = Карточка получает цвет первого правила, запросу которого она соответствует.
colour-rules-none = Правил пока нет.
colour-rules-add = Добавить правило
colour-rules-rule = Правило { $number }
colour-rules-name = Название
colour-rules-name-placeholder = Показывается с цветом; если пусто — запрос
colour-rules-query = Запрос
colour-rules-query-placeholder = label:urgent due<today
colour-rules-hue = Цвет
colour-rules-up = Переместить правило { $number } вверх
colour-rules-down = Переместить правило { $number } вниз
colour-rules-remove = Удалить правило { $number }
colour-rules-save = Сохранить правила
colour-rules-saved = Правила цвета сохранены
sort-manual = Ручной порядок
sort-priority = Приоритет
sort-due = Срок
sort-updated = Последнее изменение

filter-label = Фильтр задач
filter-placeholder = Фильтр по названию или ключу
filter-labels = Метка
filter-priority = Приоритет
filter-due = Срок
filter-due-overdue = Просрочены
filter-due-today = На сегодня
filter-due-week = В ближайшие 7 дней
filter-due-none = Без срока
filter-recent = Недавно изменённые
filter-recent-short = Недавние
filter-active = { $name }: выбрано { $count }

lane-label =
    { $count ->
        [one] { $name }, { $count } задача
        [few] { $name }, { $count } задачи
        [many] { $name }, { $count } задач
       *[other] { $name }, { $count } задачи
    }
lane-label-wip = { $name }, задач: { $count } из { $limit }
lane-wip = { $count } / { $limit }
lane-wip-range = { $count } / { $min }–{ $limit }
lane-wip-min = { $count } / { $min }+
lane-label-wip-range =
    { $count ->
        [one] { $name }, { $count } задача, WIP от { $min } до { $limit }
        [few] { $name }, { $count } задачи, WIP от { $min } до { $limit }
        [many] { $name }, { $count } задач, WIP от { $min } до { $limit }
       *[other] { $name }, { $count } задачи, WIP от { $min } до { $limit }
    }
lane-label-wip-min =
    { $count ->
        [one] { $name }, { $count } задача, минимум WIP { $min }
        [few] { $name }, { $count } задачи, минимум WIP { $min }
        [many] { $name }, { $count } задач, минимум WIP { $min }
       *[other] { $name }, { $count } задачи, минимум WIP { $min }
    }
lane-label-under =
    { $count ->
        [one] { $name }, { $count } задача, ниже минимума WIP ({ $min })
        [few] { $name }, { $count } задачи, ниже минимума WIP ({ $min })
        [many] { $name }, { $count } задач, ниже минимума WIP ({ $min })
       *[other] { $name }, { $count } задачи, ниже минимума WIP ({ $min })
    }
lane-under-minimum =
    { $count ->
        [one] { $count } задача: меньше минимума WIP ({ $min })
        [few] { $count } задачи: меньше минимума WIP ({ $min })
        [many] { $count } задач: меньше минимума WIP ({ $min })
       *[other] { $count } задачи: меньше минимума WIP ({ $min })
    }
lane-add = Добавить задачу в { $name }
lane-menu = { $name }: меню колонки
lane-add-task = Добавить задачу
lane-hide = Скрыть
lane-collapse = Свернуть
lane-move-left = Сдвинуть влево
lane-move-right = Сдвинуть вправо
lane-sort = Сортировка
lane-show-older = Показать старые ({ $count })
lane-new-task-title = Название новой задачи в { $name }
lane-new-task-placeholder = Название задачи, Enter — добавить
lane-collapsed =
    { $count ->
        [one] { $name }, { $count } задача, свёрнута. Развернуть колонку
        [few] { $name }, { $count } задачи, свёрнута. Развернуть колонку
        [many] { $name }, { $count } задач, свёрнута. Развернуть колонку
       *[other] { $name }, { $count } задачи, свёрнута. Развернуть колонку
    }

card-checklist = Пунктов чек-листа выполнено: { $done } из { $total }
card-subtasks = Подзадач выполнено: { $done } из { $total }
card-start = Начало: { $day }
card-estimate = Оценка: { $time }
# A custom field on a card: its name (the person's own words) and its value.
card-custom-field = { $field }: { $value }
card-days-in-column =
    { $count ->
        [one] { $count } день в этой колонке
        [few] { $count } дня в этой колонке
        [many] { $count } дней в этой колонке
       *[other] { $count } дня в этой колонке
    }
card-menu = Задача
card-open = Открыть
card-move-to = Переместить в
card-priority = Приоритет
card-copy-key = Копировать ключ
card-blocked = Заблокирована
# On a board across projects: the project a card belongs to, said with its coloured mark.
card-project = Проект { $name }
# Said before the status chip on a board across projects.
card-status = Статус
card-claimed = { $agent }
card-claimed-label = Взята агентом { $agent }
card-comments =
    { $count ->
        [one] { $count } комментарий
        [few] { $count } комментария
        [many] { $count } комментариев
       *[other] { $count } комментария
    }
card-files =
    { $count ->
        [one] { $count } файл
        [few] { $count } файла
        [many] { $count } файлов
       *[other] { $count } файла
    }
card-spent = Затрачено: { $time }
due-today = Сегодня

move-done = { $key } перемещена в «{ $column }»
move-done-position = { $key } перемещена на позицию { $position } в «{ $column }»
move-refused = { $key } нельзя переместить в «{ $column }»: в её проекте нет такого статуса.
move-sorted = Колонка «{ $column }» отсортирована; чтобы перемещать карточки внутри неё, выберите «Ручной порядок».
task-created = { $key } добавлена в «{ $column }»

drag-instructions = Чтобы взять задачу, нажмите Пробел. Стрелками перемещайте её между колонками и внутри колонки. Нажмите Пробел ещё раз, чтобы отпустить, или Esc, чтобы отменить.
drag-start = { $key } взята.
drag-over = { $key } над «{ $column }».
drag-end = { $key } отпущена в «{ $column }».
drag-cancel = Перемещение { $key } отменено.

action-card-left = Переместить задачу в колонку слева
action-card-right = Переместить задачу в колонку справа
action-card-up = Переместить задачу вверх
action-card-down = Переместить задачу вниз
action-column-left = Сдвинуть колонку влево
action-column-right = Сдвинуть колонку вправо

## Task panel

panel-label = Задача { $key }
panel-close = Закрыть панель
panel-copy-key = Копировать ключ
panel-copied = Скопировано: { $key }
panel-title = Название
panel-status = Статус: { $name }. Изменить статус
panel-status-menu = Статус
panel-description = Описание
panel-no-description = Нет описания.
panel-edit = Изменить
panel-save = Сохранить
prop-priority = Приоритет
prop-priority-value = Приоритет: { $value }
prop-type = Тип
prop-type-value = Тип: { $value }
prop-start = Начало
prop-due = Срок
prop-estimate = Оценка
prop-spent = Затрачено
prop-labels = Метки
prop-labels-edit = Изменить метки
label-search = Найти или создать метку
label-search-placeholder = Найти или создать…
label-create-named = Создать метку «{ $name }»
label-create-title = Новая метка
label-create-first = В этом проекте пока нет меток. Новая метка будет добавлена к этой задаче.
label-create = Создать
prop-progress = Прогресс
prop-none = Нет
prop-left = Осталось: { $time }
prop-over-by = превышение на { $time }
prop-date-value = { $name }: { $value }
# A date with how far off it is: "Due: Nov 19, 8 days ago".
prop-date-value-away = { $name }: { $value }, { $away }
prop-duration-placeholder = например, 1h 30m

## The task panel's bar, sections and tabs

panel-own-window = Открыть в отдельном окне
panel-close-window = Закрыть окно
panel-menu = Меню задачи
panel-duplicate = Дублировать
panel-duplicate-alone = Дублировать без подзадач
panel-duplicated = Задача продублирована
panel-release = Снять захват агента
panel-move = Переместить в другой проект…

## Moving tasks to another project

move-to-title =
    { $count ->
        [1] Переместить в другой проект
        [one] Переместить { $count } задачу в другой проект
        [few] Переместить { $count } задачи в другой проект
        [many] Переместить { $count } задач в другой проект
       *[other] Переместить { $count } задачи в другой проект
    }
move-to-project = Проект
move-to-choose-project = Выберите проект
# A project in the list of targets.
move-to-project-option = { $key } · { $name }
move-to-no-project = Нет другого активного проекта, куда можно переместить.
move-to-checking = Проверяем, что потребуется для перемещения…
move-to-nothing = Эти задачи уже в этом проекте.
# $subtasks is how many subtasks move with the task, at any depth.
move-to-keys-one =
    { $subtasks ->
        [0] { $from } станет { $to }.
        [1] { $from } станет { $to }, и её подзадача перейдёт вместе с ней.
        [one] { $from } станет { $to }, и её { $subtasks } подзадача перейдёт вместе с ней.
        [few] { $from } станет { $to }, и её { $subtasks } подзадачи перейдут вместе с ней.
        [many] { $from } станет { $to }, и её { $subtasks } подзадач перейдут вместе с ней.
       *[other] { $from } станет { $to }, и её { $subtasks } подзадачи перейдут вместе с ней.
    } Комментарии, файлы, время и связи переносятся, а по старым ключам задача по-прежнему находится.
move-to-keys-many =
    { $count ->
        [1] Одна задача получит новый ключ в { $project }.
        [one] { $count } задача с учётом подзадач получит новый ключ в { $project }.
        [few] { $count } задачи с учётом подзадач получат новые ключи в { $project }.
        [many] { $count } задач с учётом подзадач получат новые ключи в { $project }.
       *[other] { $count } задачи с учётом подзадач получат новые ключи в { $project }.
    } Комментарии, файлы, время и связи переносятся, а по старым ключам задачи по-прежнему находятся.
move-to-all-match = В { $project } для каждого из них есть статус, тип и метка с тем же названием.
move-to-map-intro = В { $project } нет ничего с такими же названиями. Выберите, чем они станут там:
move-to-map-statuses = Статусы
move-to-map-types = Типы
move-to-map-labels = Метки
# $name is a status, type or label of the tasks; $count how many of them have it.
move-to-map-row =
    { $count ->
        [one] { $name } ({ $count } задача)
        [few] { $name } ({ $count } задачи)
        [many] { $name } ({ $count } задач)
       *[other] { $name } ({ $count } задачи)
    }
move-to-map-choice = Чем станет «{ $name }»
move-to-leave-off = Не переносить
move-to-fields-left-off = В { $project } нет полей с тем же названием и видом, поэтому эти значения не переносятся:
# $name is a custom field of the tasks; $count how many of them have a value of it.
move-to-fields-row =
    { $count ->
        [one] { $name } ({ $count } задача)
        [few] { $name } ({ $count } задачи)
        [many] { $name } ({ $count } задач)
       *[other] { $name } ({ $count } задачи)
    }
# The target project requires these custom fields; $project is its key.
move-to-required = В { $project } эти поля обязательны; задайте значения перемещаемым задачам:
move-to-required-defaults = В { $project } эти поля обязательны; перемещаемые задачи получат значения по умолчанию:
move-to-versions-left-off = В { $project } нельзя планировать задачи на эти версии, поэтому они будут сняты:
# $name is a version the tasks are planned for; $count how many of them.
move-to-versions-row =
    { $count ->
        [one] { $name } ({ $count } задача)
        [few] { $name } ({ $count } задачи)
        [many] { $name } ({ $count } задач)
       *[other] { $name } ({ $count } задачи)
    }
move-to-sprints-left = Задача может быть только в спринте своего проекта, поэтому в { $project } перемещаемые задачи покинут эти спринты:
# $name is a sprint the tasks are in; $count how many of them.
move-to-sprints-row =
    { $count ->
        [one] { $name } ({ $count } задача)
        [few] { $name } ({ $count } задачи)
        [many] { $name } ({ $count } задач)
       *[other] { $name } ({ $count } задачи)
    }
move-to-confirm = Переместить
move-to-done = Перемещено: теперь это задача { $key }.
move-to-done-many =
    { $count ->
        [1] Одна задача перемещена в { $project }.
        [one] { $count } задача перемещена в { $project }.
        [few] { $count } задачи перемещены в { $project }.
        [many] { $count } задач перемещено в { $project }.
       *[other] { $count } задачи перемещено в { $project }.
    }
panel-blocked-by =
    { $count ->
        [0] Заблокирована
        [one] Заблокирована: { $keys }
        [few] Заблокирована: { $keys }
        [many] Заблокирована: { $keys }
       *[other] Заблокирована: { $keys }
    }
panel-claimed = Взята агентом { $agent } до { $time }
task-window-missing = Эту задачу нельзя показать.
# The title of a task's own window: the task's key and its title.
task-window-title = { $key } · { $title }

subtasks-title = Подзадачи
subtasks-add = Добавить подзадачу
subtasks-new = Новая подзадача
subtasks-new-placeholder = Название подзадачи
subtasks-close = Закрыть { $key }
subtasks-reopen = Открыть снова { $key }
subtasks-menu = Подзадача { $key }
subtasks-move-up = Переместить вверх
subtasks-move-down = Переместить вниз

links-title = Связи
links-add = Добавить связь
links-none = Нет связей.
links-kind = Вид связи
links-other = Ключ задачи
links-other-placeholder = Ключ, например TM-12
links-remove = Удалить связь: { $kind } { $key }
links-removed = Связь удалена
links-lag =
    { $days ->
        [one] +{ $days } день
        [few] +{ $days } дня
        [many] +{ $days } дней
       *[other] +{ $days } дня
    }
links-lag-none = Без задержки
links-lag-label = Задержка в днях
links-lag-edit =
    { $days ->
        [0] Связь с { $key } без задержки. Изменить
        [one] Задержка +{ $days } день на связи с { $key }. Изменить
        [few] Задержка +{ $days } дня на связи с { $key }. Изменить
        [many] Задержка +{ $days } дней на связи с { $key }. Изменить
       *[other] Задержка +{ $days } дня на связи с { $key }. Изменить
    }
links-lag-changed = Задержка изменена
relation-blocks = Блокирует
relation-blocked_by = Заблокирована
relation-relates = Связана с
relation-duplicates = Дублирует
relation-duplicated_by = Дублируется в
relation-clones = Копия
relation-cloned_by = Скопирована в
relation-subtask_of = Подзадача
relation-parent_of = Родитель

files-title = Файлы
files-attach = Прикрепить файлы
files-none = Нет файлов. Перетащите файлы сюда, чтобы прикрепить их.
files-attached =
    { $count ->
        [1] Файл прикреплён
        [one] { $count } файл прикреплён
        [few] { $count } файла прикреплено
        [many] { $count } файлов прикреплено
       *[other] { $count } файла прикреплено
    }
files-attach-failed = Не удалось прикрепить { $name }
files-drop-here = Отпустите, чтобы прикрепить к { $key }
files-open = Открыть
files-save = Сохранить копию…
files-remove = Удалить
files-removed = Удалено: { $name }
files-menu = Файл { $name }
files-cover = Обложка
files-use-as-cover = Сделать обложкой карточки
files-stop-cover = Убрать с обложки карточки
files-cover-set = { $name } — обложка карточки
files-cover-cleared = У карточки нет выбранной обложки
files-version-short = v{ $number }
files-versions-named = Версии файла { $name }, сейчас версия { $number }
files-versions-title = Версии файла { $name }
files-versions-open = Версии…
files-version-current = Текущая
files-version-meta = { $time }, { $size }, загрузил(а): { $who }
files-version-download = Скачать
files-version-download-named = Скачать версию { $number }
files-version-restore = Восстановить
files-version-restore-named = Восстановить версию { $number }
files-version-delete = Удалить
files-version-delete-named = Удалить версию { $number } насовсем
files-version-restored = Версия { $number } файла { $name } снова текущая
files-version-deleted = Версия { $number } файла { $name } удалена насовсем
files-version-upload = Загрузить новую версию…
files-version-uploaded = Загружена новая версия файла { $name }
files-version-unchanged = { $name } совпадает с текущей версией; ничего не изменилось
files-version-pruned =
    { $count ->
        [1] Самая старая версия перемещена в корзину.
        [one] { $count } самая старая версия перемещена в корзину.
        [few] { $count } самые старые версии перемещены в корзину.
        [many] { $count } самых старых версий перемещены в корзину.
       *[other] { $count } самой старой версии перемещены в корзину.
    }
files-versions-keep =
    { $count ->
        [1] Хранится только самая новая версия; более старые уходят в корзину.
        [one] Хранится { $count } самая новая версия; более старые уходят в корзину.
        [few] Хранятся { $count } самые новые версии; более старые уходят в корзину.
        [many] Хранятся { $count } самых новых версий; более старые уходят в корзину.
       *[other] Хранится { $count } самой новой версии; более старые уходят в корзину.
    }
files-same-name-title = Файл с таким именем уже прикреплён
files-same-name =
    { $count ->
        [1] «{ $name }» уже прикреплён здесь. Загрузить его как новую версию этого файла или прикрепить отдельным файлом?
        [one] Имена { $count } из этих файлов уже есть среди прикреплённых здесь. Загрузить их как новые версии или прикрепить отдельными файлами?
        [few] Имена { $count } из этих файлов уже есть среди прикреплённых здесь. Загрузить их как новые версии или прикрепить отдельными файлами?
        [many] Имена { $count } из этих файлов уже есть среди прикреплённых здесь. Загрузить их как новые версии или прикрепить отдельными файлами?
       *[other] Имена { $count } из этих файлов уже есть среди прикреплённых здесь. Загрузить их как новые версии или прикрепить отдельными файлами?
    }
files-same-name-version = Новая версия
files-same-name-separate = Отдельный файл
files-same-name-remember = Поступать так же до конца сеанса

activity-tabs = Комментарии и история
comments-title = Комментарии
comments-none = Комментариев пока нет.
comment-me = Я
comment-agent = Агент · { $via }
comment-label = Комментарий: { $author }, { $time }
comment-menu = Комментарий
comment-edit = Изменить
comment-edit-field = Текст комментария
comment-delete = Переместить в корзину
comment-trashed = Комментарий перемещён в корзину
comment-edited =
    { $count ->
        [one] изменён · { $count } прежняя версия
        [few] изменён · { $count } прежние версии
        [many] изменён · { $count } прежних версий
       *[other] изменён · { $count } прежней версии
    }
comment-earlier = Прежние версии
comment-replaced = Заменено { $time }, автор: { $actor }
comment-quote = Цитировать в ответе
# The last line of a quote in a reply: where the quoted text comes from. { $link } is the comment's link, such as TM-41#c-1a2b3c4d.
comment-quote-source = — { $link }
comment-link-gone = Комментария по этой ссылке больше нет в { $key }.
comment-draft-kept = Несохранённые изменения этого комментария сохранились с прошлого раза.
comment-draft-continue = Продолжить
comment-draft-discard = Отбросить их
composer-label = Написать комментарий
composer-placeholder = Напишите комментарий. Ctrl+Enter — отправить.
composer-send = Отправить
via-app = приложение
via-cli = командная строка
via-mcp = MCP

history-title = История
history-none = Изменений нет.
history-by = { $actor } · { $via } · { $time }
history-by-reverted = { $actor } · { $via } · { $time } · откачено
history-confirmed-by-you = Вы разрешили это по запросу агента.
history-created = Создана { $key }
history-changed = { $field }: { $before } → { $after }
# A long value the activity log keeps only the beginning of; the item itself
# holds the whole text.
history-value-cut = { $value }…
history-set = { $field }: { $value }
history-cleared = { $field }: очищено
history-description = Описание изменено
history-moved = Перемещена в своей колонке
history-subtask-moved = Перемещена среди подзадач родителя
history-older = Показать более ранние изменения
history-claimed = Взята агентом { $agent }
history-released = Захват снят
history-comment-added = Комментарий добавлен
history-comment-edited = Комментарий изменён
history-comment-trashed = Комментарий перемещён в корзину
history-comment-restored = Комментарий восстановлен
history-file-attached = Файл прикреплён: { $name }
history-file-version = Изменилась текущая версия файла
history-file-version-named = Изменилась текущая версия файла { $name }
history-file-trashed = Файл удалён
history-file-restored = Файл восстановлен
history-link-added = Связь добавлена: { $kind } { $key }
history-link-removed = Связь удалена: { $kind } { $key }
history-another-task = другая задача
history-revert = Откатить изменение от { $time }
history-reverted-toast = Изменение откачено
history-not-reverted = Изменение не откачено
history-was-reverted = откачено
history-field-title = Название
history-field-description = Описание
history-field-status = Статус
history-field-type = Тип
history-field-priority = Приоритет
history-field-labels = Метки
history-field-parent = Родитель
history-field-start_date = Начало
history-field-due_date = Срок
history-field-estimate = Оценка
history-field-progress = Прогресс
history-field-rank = Позиция
history-field-project = Проект
history-field-claim = Захват
history-field-reminder = Напоминание
history-field-name = Название
history-field-hue = Цвет
history-field-icon = Значок
history-field-modules = Разделы
history-field-key = Ключ
history-field-state = Состояние
history-field-category = Категория
history-field-wip_limit = Лимит WIP
history-field-wip_min = Минимум WIP
history-field-work_kind = Тип работы
history-work-kind-gone = удалённый тип работы
history-field-glyph = Форма
history-field-is_default = По умолчанию
history-field-slug = Адрес
history-field-body = Текст
history-field-date = День
history-field-minutes = Длительность
history-field-note = Заметка
history-field-agent_brief = Инструкция для агентов
history-field-home = Главная страница
history-field-template = Шаблон
history-field-cover = Обложка карточки
history-cover-gone = удалённое изображение

## Preferences: appearance

preferences-theme = Тема
preferences-accent = Акцентный цвет
preferences-density = Плотность
preferences-accent-about = Для выделения, фокуса и главного действия.
preferences-interface = Интерфейс
preferences-density-about = В компактном режиме на экране помещается больше строк и карточек.
preferences-reduce-motion = Меньше анимации
preferences-reduce-motion-about = Если выключено здесь, следует настройке рабочего стола.
theme-system = Системная
accent-system = Как на рабочем столе

## Time: the Time tab, the timer and quick log

time-title = Время
time-total = Всего
time-log = Учесть время
time-log-save = Учесть
time-none = Время пока не учтено.
time-entries = Записи времени
time-duration = Длительность
time-duration-invalid = Введите длительность от 1 минуты до 24 часов, например 1h 30m, 90m, 1,5h или 1:30.
time-day = День
time-note = Заметка
time-note-placeholder = Что сделано
time-work-kind = Тип работы
time-no-work-kind = Без типа работы
timer-kind = Тип работы для таймера
timer-start-as = Запустить таймер как
time-entry-label = { $day }, { $duration }, автор: { $author }
time-entry-menu = Действия с записью времени
time-edit = Изменить
time-edit-label = Изменить запись за { $day }
time-delete = Удалить
time-deleted = Запись времени удалена
time-quick = +30 мин
# Begins with the button's text, so that the name holds what is on screen.
time-quick-label = { time-quick }: учесть 30 минут за сегодня
time-logged-quick = 30 минут учтено в { $key }
timer-start = Запустить таймер
timer-stop = Остановить таймер и учесть время
timer-pause = Приостановить таймер
timer-resume = Продолжить таймер
timer-running-label = Таймер идёт, { $time }. Остановить и учесть время
timer-paused-label = Таймер на паузе: { $time }. Остановить и учесть время
timer-logged = { $time } учтено в { $key }
timer-nothing-logged = Таймер проработал меньше полминуты; время не учтено.
timer-chip-label = Таймер
timer-chip-open = Таймер идёт, { $time }, задача { $key }: { $title }. Открыть задачу
timer-chip-open-paused = Таймер на паузе: { $time }, задача { $key }: { $title }. Открыть задачу
timer-chip-open-long = { $hours ->
    [1] Таймер идёт больше часа, { $time }, задача { $key }: { $title }. Открыть задачу
    [one] Таймер идёт больше { $hours } часа, { $time }, задача { $key }: { $title }. Открыть задачу
    [few] Таймер идёт больше { $hours } часов, { $time }, задача { $key }: { $title }. Открыть задачу
    [many] Таймер идёт больше { $hours } часов, { $time }, задача { $key }: { $title }. Открыть задачу
   *[other] Таймер идёт больше { $hours } часа, { $time }, задача { $key }: { $title }. Открыть задачу
}
timer-chip-open-kind = Таймер идёт, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
timer-chip-open-paused-kind = Таймер на паузе: { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
timer-chip-open-long-kind = { $hours ->
    [1] Таймер идёт больше часа, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
    [one] Таймер идёт больше { $hours } часа, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
    [few] Таймер идёт больше { $hours } часов, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
    [many] Таймер идёт больше { $hours } часов, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
   *[other] Таймер идёт больше { $hours } часа, { $time }, задача { $key }: { $title }, тип работы: { $kind }. Открыть задачу
}

## Reminders

prop-reminder = Напоминание
reminder-title = Напоминание
reminder-kind = Когда напомнить
reminder-at = В заданное время
reminder-due = До срока
reminder-moment = Дата и время
reminder-days = Дней до срока
reminder-days-before =
    { $count ->
        [one] день до срока, в
        [few] дня до срока, в
        [many] дней до срока, в
       *[other] дня до срока, в
    }
reminder-before-due =
    { $count ->
        [0] в день срока
        [one] за { $count } день до срока
        [few] за { $count } дня до срока
        [many] за { $count } дней до срока
       *[other] за { $count } дня до срока
    }
reminder-time = Время суток
reminder-time-default = Пусто: время напоминаний пространства, { $time }
reminder-no-due = У задачи пока нет срока; напоминание ждёт, пока он появится.
reminder-note = Текст напоминания
reminder-note-placeholder = Текст напоминания (необязательно)
reminder-set = Установить напоминание
reminder-remove = Удалить

## History of time and reminders

history-time-logged = Время учтено: { $time }
history-time-edited = Запись времени изменена
history-time-deleted = Запись времени удалена
history-time-restored = Запись времени восстановлена
history-reminder-set = Напоминание установлено
history-reminder-cleared = Напоминание удалено

## The time report

report-from = Первый день
report-to = Последний день
report-this-week = Эта неделя
report-last-week = Прошлая неделя
report-this-month = Этот месяц
report-last-month = Прошлый месяц
report-project = Проект
report-all-projects = Все проекты
report-group-by = Группировка
report-this-year = Этот год
report-subprojects = С подпроектами
report-by-day = День
report-by-week = Неделя
report-by-month = Месяц
report-by-task = Задача
report-by-project = Проект
report-by-person = Человек
report-by-work_kind = Тип работы
report-work-kind = Тип работы
report-all-work-kinds = Все типы работы
report-no-work-kind = Без типа работы
report-agent = Агент
report-export = Экспорт
report-export-groups = Экспортировать строки в CSV
report-export-entries = Экспортировать записи в CSV
report-exported = Отчёт о времени экспортирован
# The name of a saved file, without its extension; { $from } and { $to } are days such as 2026-11-01.
report-file-groups = отчёт-о-времени-{ $from }-{ $to }
report-file-entries = записи-времени-{ $from }-{ $to }
report-entries = Записи
report-time = Время
report-share = Доля времени
report-total = Всего
report-none = За эти дни время не учтено.
report-table = Время, учтённое с { $from } по { $to }

## Choices

# A choice field's accessible name: its own name, then the value it shows.
select-name = { $label }: { $value }
