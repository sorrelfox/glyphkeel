# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Versions (releases) and the roadmap

view-roadmap = Дорожная карта

version-status-open = Открыта
version-status-locked = Заблокирована
version-status-closed = Закрыта
version-sharing-none = Только этот проект
version-sharing-descendants = Этот проект и его подпроекты

## The task panel's version

prop-version = Версия
prop-version-value = Версия: { $value }
# The version picker's name when the version isn't open: its name, then its status (Locked, Closed).
prop-version-value-status = Версия: { $value } { $status }
prop-version-shared = { $name } (из { $project })
prop-version-loading = Загрузка версий…
prop-version-none-open = Нет открытых версий
prop-version-clear = Без версии
history-field-fix_version = Версия
history-version-gone = удалённая версия
activity-entity-version = Версия

## The roadmap page

roadmap-title = Дорожная карта { $project }
roadmap-new-version = Новая версия
roadmap-show-closed = { $count ->
        [0] Показать закрытые версии
       *[other] Показать закрытые версии ({ $count })
    }
roadmap-unplanned = { $count ->
        [1] Одна открытая задача не запланирована ни в одну версию.
        [one] { $count } открытая задача не запланирована ни в одну версию.
        [few] { $count } открытые задачи не запланированы ни в одну версию.
        [many] { $count } открытых задач не запланированы ни в одну версию.
       *[other] { $count } открытой задачи не запланированы ни в одну версию.
    }
roadmap-error = Не удалось прочитать дорожную карту: { $message }
roadmap-empty = Версий пока нет. Версия объединяет задачи одного выпуска с его датами и прогрессом.
roadmap-all-closed = Все версии закрыты. Покажите закрытые версии, чтобы их увидеть.
roadmap-due = Срок: { $date }
roadmap-starts = Начало: { $date }
roadmap-no-dates = Без дат
roadmap-late = Опаздывает
roadmap-shared-from = Из { $project }
roadmap-shared = Общая с подпроектами
roadmap-version-menu = Версия { $name }
roadmap-edit = Изменить…
roadmap-reopen = Открыть снова
roadmap-close = Закрыть версию
roadmap-delete = Удалить версию
roadmap-progress-label = Прогресс: { $name }
roadmap-progress = { $total ->
        [1] Закрыто { $closed } из одной задачи, готово { $percent }
        [one] Закрыто { $closed } из { $total } задачи, готово { $percent }
        [few] Закрыто { $closed } из { $total } задач, готово { $percent }
        [many] Закрыто { $closed } из { $total } задач, готово { $percent }
       *[other] Закрыто { $closed } из { $total } задачи, готово { $percent }
    }
roadmap-tasks = { $count ->
        [1] Одна задача
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }
roadmap-tasks-of = Задачи: { $name }
roadmap-task-closed = Закрыта

roadmap-new-title = Новая версия
roadmap-edit-title = Изменить { $name }
roadmap-create = Создать
roadmap-save = Сохранить
roadmap-field-name = Название
roadmap-field-start = Дата начала
roadmap-field-due = Срок
roadmap-field-status = Статус
roadmap-field-sharing = Используется в
roadmap-field-description = Описание
roadmap-created = Версия { $name } создана
roadmap-changed = Версия { $name } изменена
roadmap-reopened = Версия { $name } снова открыта
roadmap-closed = Версия { $name } закрыта

roadmap-close-title = Закрыть { $name }
roadmap-close-open-tasks = { $count ->
        [0] Все её задачи закрыты.
        [1] Одна из её задач ещё открыта.
        [one] { $count } из её задач ещё открыта.
        [few] { $count } из её задач ещё открыты.
        [many] { $count } из её задач ещё открыты.
       *[other] { $count } из её задач ещё открыты.
    }
roadmap-close-move = Открытые задачи перенести в
roadmap-close-to-none = Без версии
roadmap-close-keep = Оставить в этой версии

roadmap-delete-title = Удалить { $name }?
roadmap-delete-body = { $count ->
        [0] В ней нет запланированных задач. Отмена вернёт её.
        [1] Её единственная задача останется без версии. Отмена вернёт и её, и задачу.
        [one] Её { $count } задача останется без версии. Отмена вернёт всё.
        [few] Её { $count } задачи останутся без версии. Отмена вернёт всё.
        [many] Её { $count } задач останутся без версии. Отмена вернёт всё.
       *[other] Её { $count } задачи останутся без версии. Отмена вернёт всё.
    }
roadmap-deleted = Версия { $name } удалена

## The Gantt chart's version markers

gantt-version-marker = Версия { $name }, срок { $date }

roadmap-burnup = Диаграмма выполнения
# $name is the version's name.
roadmap-burnup-named = Диаграмма выполнения: { $name }
