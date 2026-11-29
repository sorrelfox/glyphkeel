# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Dashboards: named pages of widgets, for the whole workspace or pinned to a
## project. Each widget shows a count, a list, a chart from the reports, a
## note or the latest changes.

view-dashboards = Дашборды
action-dashboards = Дашборды
activity-entity-dashboard = Дашборд

dashboards-choose = Дашборд
# A dashboard pinned to a project, in the choice of dashboards: its name and the project's key.
dashboards-option-project = { $name } ({ $project })
dashboards-empty = Дашбордов пока нет. Стартовый дашборд показывает открытые, просроченные и скоро истекающие задачи, открытые задачи по статусам, созданные и закрытые задачи и последние изменения.
dashboards-create-starter = Создать стартовый дашборд
dashboards-create-empty = Создать пустой
# The name the starter dashboard gets.
dashboards-starter-name = Обзор
dashboards-new = Новый дашборд
dashboards-new-title = Новый дашборд
dashboards-edit-title = Изменить «{ $name }»
dashboards-field-name = Название
dashboards-field-description = Описание
dashboards-field-project = Закреплён за
dashboards-whole-workspace = Всё пространство
dashboards-field-starter = Начать со стартовых виджетов
dashboards-create = Создать
dashboards-save = Сохранить
dashboards-created = Дашборд «{ $name }» создан.
dashboards-changed = Дашборд «{ $name }» изменён.
dashboards-deleted = Дашборд «{ $name }» удалён.
dashboards-menu = Меню дашборда
dashboards-rename = Переименовать или описать…
# In the dashboard menu, when the page was opened from a project: pins the dashboard shown to it.
dashboards-pin-here = Закрепить за { $project }
dashboards-pinned = Дашборд «{ $name }» закреплён за { $project }.
dashboards-delete = Удалить дашборд
dashboards-delete-confirm = Удалить дашборд «{ $name }»? То, что показывают его виджеты, не изменится; «Отменить» вернёт дашборд.
dashboards-no-widgets = На этом дашборде пока нет виджетов.
dashboards-add-widget = Добавить виджет
dashboards-grid = Виджеты

## A widget's frame: its title, its menu, moving and resizing it

widget-menu = Меню: { $title }
widget-edit = Изменить…
widget-wider = Шире
widget-narrower = Уже
widget-earlier = Переместить раньше
widget-later = Переместить позже
widget-remove = Убрать
widget-added = Виджет «{ $title }» добавлен.
widget-changed = Виджет «{ $title }» изменён.
widget-removed = Виджет «{ $title }» убран.
# Read out after a widget moved.
widget-moved = «{ $title }» теперь на месте { $place } из { $count }.
widget-move-handle = Переместить { $title }
widget-move-keys = Перетащите или нажимайте клавиши со стрелками.
# Read out while a widget is dragged with the pointer.
widget-drag-start = Перемещение «{ $title }».
widget-drag-over = Над местом { $place } из { $count }.
widget-drag-end = «{ $title }» помещён на место { $place } из { $count }.
widget-drag-cancel = Перемещение «{ $title }» отменено.
widget-width = Ширина: { $title }
widget-width-value = { $width ->
        [1] Одна колонка
        [one] { $width } колонка
        [few] { $width } колонки
        [many] { $width } колонок
       *[other] { $width } колонки
    }
widget-open-list = Открыть списком
widget-as-table = Таблица
widget-error = Виджет не удаётся показать: { $message }

## What widgets show

widget-tasks = { $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }
# Under a list cut short: how many more tasks match.
widget-more = { $count ->
        [one] и ещё { $count }
        [few] и ещё { $count }
        [many] и ещё { $count }
       *[other] и ещё { $count }
    }
widget-no-tasks = Задач нет.
widget-due = Срок { $date }
# A bar of the tasks without a value for the field.
widget-no-value = Нет
widget-time-total = Учтено { $total }, { $period }
widget-no-time = За этот период время не учтено.
widget-no-versions = Открытых версий нет.
widget-version-progress = Закрыто { $closed } из { $total } ({ $percent })
widget-version-label = Ход версии { $name }
widget-no-activity = Изменений нет.
widget-no-failures = Сбоев нет.
# A failed automation run: the rule's name and why.
widget-run = { $rule }: { $message }

## The kinds of widget: their own titles and what they show

widget-kind-query_count = Число задач
widget-kind-query_list = Список задач
widget-kind-tasks_by_field = Задачи по полю
widget-kind-due_soon = Скоро срок
widget-kind-overdue = Просроченные
widget-kind-created_closed = Создано и закрыто
widget-kind-cumulative_flow = Накопительная диаграмма
widget-kind-cycle_time = Время цикла
widget-kind-time_report = Учтённое время
widget-kind-burndown = Диаграмма сгорания
widget-kind-version_progress = Ход версии
widget-kind-burnup = Диаграмма выполнения
widget-kind-velocity = Скорость спринтов
widget-kind-estimate_accuracy = Точность оценок
widget-kind-workload = Загрузка этой недели
widget-kind-activity = Последняя активность
widget-kind-automation_failures = Сбои автоматизации
widget-kind-note = Заметка
# The title of a widget that counts the open tasks (query is:open), as the starter dashboard has.
widget-open-tasks = Открытые задачи
# The titles of a widget that counts tasks by a field; a custom field by its name.
widget-tasks-by = Задачи по полю «{ $field }»
widget-tasks-by-status = Задачи по статусу
widget-tasks-by-priority = Задачи по приоритету
widget-tasks-by-type = Задачи по типу
widget-tasks-by-label = Задачи по метке
# The fields tasks can be counted by, in the widget's settings.
widget-count-by-status = Статус
widget-count-by-priority = Приоритет
widget-count-by-type = Тип
widget-count-by-label = Метка
widget-help-query_count = Сколько задач подходит под запрос.
widget-help-query_list = Первые задачи, подходящие под запрос.
widget-help-tasks_by_field = Открытые задачи по статусу, приоритету, типу, метке или настраиваемому полю, в виде полос. Запрос сужает выбор; чтобы считать другие задачи, укажите в нём их состояние, например is:closed, category:done или status:Done.
widget-help-due_soon = Открытые задачи со сроком в ближайшие дни.
widget-help-overdue = Открытые задачи с истёкшим сроком.
widget-help-created_closed = Созданные и закрытые задачи по периодам.
widget-help-cumulative_flow = Задачи в каждом статусе по периодам.
widget-help-cycle_time = Сколько задачи шли от начала до закрытия.
widget-help-time_report = Время, учтённое за последние дни.
widget-help-burndown = Работа, ещё открытая в активном спринте проекта.
widget-help-version_progress = Насколько продвинулись открытые версии проекта.
widget-help-burnup = Объём и выполненная работа версии или активного спринта по дням, с прогнозом.
widget-help-velocity = Сколько работы каждый завершённый спринт взял и выполнил, со средним за три последних.
widget-help-estimate_accuracy = Как время, учтённое на закрытых задачах, соотносится с их оценками, по типам; 90 дней, если не задано иное.
widget-help-workload = Запланированная на эту неделю работа в сравнении с ёмкостью и задачи, из которых она складывается.
widget-help-activity = Последние изменения.
widget-help-automation_failures = Неудачные запуски правил автоматизации.
widget-help-note = Заметка в Markdown.

## Adding and editing a widget

widget-new-title = Добавить виджет
widget-edit-title = Изменить «{ $title }»
widget-field-kind = Показывает
widget-field-title = Заголовок
widget-field-query = Запрос
# What an empty query field shows: an example query, in the query language (not translated).
widget-query-placeholder = is:open label:bug
# What the empty fields show: the default number of days and of rows.
widget-days-placeholder = 7
widget-limit-placeholder = 10
widget-field-project = Проект
widget-field-version = Версия
widget-version-active-sprint = Активный спринт
widget-any-project = Все проекты
widget-dashboard-project = Проект дашборда
widget-field-field = Считать по
widget-field-limit = Строк
widget-field-days = Дней
widget-field-text = Заметка
widget-field-width = Ширина
widget-add = Добавить
widget-save = Сохранить

## The project menu in the header: the dashboards pinned to the project

project-dashboards = Дашборды
# Opens the dashboards page from a project, to pin a dashboard to it, when none is pinned yet.
project-dashboards-pin = Закрепить дашборд здесь…
project-dashboards-all = Все дашборды…
