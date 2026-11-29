# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

# Automation rules: the Automation tab of the project settings, its rule
# editor, the dry run and the run log, and how history names a rule.

## Project settings › Automation

project-settings-automation = Автоматизация
automation-intro = Когда с задачей, подходящей под условие, что-то происходит, правило вносит свои изменения. К ним применяются правила статусов, а история называет правило; «Отменить» отменяет ваше изменение вместе с тем, что сделали после него правила.
automation-none = Правил пока нет.
automation-new = Новое правило
automation-list = Правила
automation-workspace = Всё пространство
# The accessible name of the switch that turns a rule on or off.
automation-enabled-label = Выполнять { $name }
automation-edit = Изменить
# The accessible names of a rule's buttons; $name is the rule's name.
automation-edit-label = Изменить { $name }
automation-delete-label = Удалить { $name }
automation-runs-label = Запуски: { $name }
automation-runs-show = Запуски
automation-runs-none = Ещё не запускалось.
automation-held = Создано агентом: подчиняется правилам для агентов
# $time is a date and time, already formatted.
automation-last-run = Последний запуск { $time }
automation-run-done = Выполнено
automation-run-failed = Сбой
automation-run-limited = Не запущено
automation-run-changes = { $count ->
        [0] Без изменений
        [1] Одно изменение
        [one] { $count } изменение
        [few] { $count } изменения
        [many] { $count } изменений
       *[other] { $count } изменения
    }
toast-automation-saved = Правило сохранено
toast-automation-changed = Правило изменено
toast-automation-deleted = Правило удалено

## What sets a rule off

automation-trigger-task_created = Создана задача
automation-trigger-field_changed = Изменилось поле
automation-trigger-moved_to_status = Задача перешла в статус
automation-trigger-comment_added = Добавлен комментарий
automation-trigger-due_date_reached = Наступил срок
automation-trigger-overdue = Срок прошёл
automation-trigger-schedule = По расписанию
automation-trigger-commit_mentioned = Коммит упоминает задачу
automation-when-any-field = Изменилось поле
# $fields lists the fields, already joined for the language.
automation-when-fields = { $count ->
        [one] Изменилось: { $fields }
       *[other] Изменилось: { $fields }
    }
automation-when-moved-any = Задача перешла в другой статус
automation-when-moved = Задача перешла в статус { $status }
# $time is a time of day, HH:MM.
automation-when-daily = Каждый день в { $time }
automation-when-commit-any = Коммит упоминает задачу
# $keywords: the words, joined as a list in the person's language ("fixes and closes").
automation-when-commit =
    { $count ->
        [one] Перед ключом задачи в коммите стоит { $keywords }
       *[other] Перед ключом задачи в коммите стоит одно из слов: { $keywords }
    }
# $day is a day of the week, already in the language.
automation-when-weekly = Каждую неделю: { $day }, в { $time }

## What a rule does

automation-action-set_fields = Задать поле
automation-action-add_label = Добавить метку
automation-action-remove_label = Убрать метку
automation-action-move_to_status = Перевести в статус
automation-action-add_comment = Добавить комментарий
automation-action-create_subtask = Создать подзадачу
automation-action-create_linked_task = Создать связанную задачу
automation-action-notify = Уведомить меня

## Task fields, as rules name them

automation-field-title = Название
automation-field-description = Описание
automation-field-status = Статус
automation-field-type = Тип
automation-field-priority = Приоритет
automation-field-labels = Метки
automation-field-start_date = Дата начала
automation-field-due_date = Срок
automation-field-estimate = Оценка
automation-field-progress = Прогресс
automation-field-fix_version = Версия
automation-field-parent = Родительская задача

## The rule editor

automation-editor-new = Новое правило
automation-editor-edit = Изменить правило
automation-name = Название
automation-scope = Действует на
# $project is a project's key.
automation-scope-project = Этот проект ({ $project })
automation-scope-workspace = Все проекты
automation-enabled = Выполнять правило
automation-trigger = Когда
automation-trigger-fields = Какие поля
automation-trigger-fields-any = Не отмечайте ни одного, чтобы подходило любое поле.
automation-trigger-status = В какой статус
automation-trigger-keywords = Слова перед ключом задачи
# An example of what may be typed; the words stay as typed, they are not translated by the app.
automation-trigger-keywords-placeholder = fixes, closes
automation-trigger-keywords-help = В сообщении коммита одно из них должно стоять прямо перед ключом, например «fixes TM-41». Оставьте пустым для любого коммита, упоминающего задачу. Первое сканирование репозитория и коммиты старше правила его не запускают.
automation-status-any = Любой статус
automation-every = Как часто
automation-every-daily = Каждый день
automation-every-weekly = Каждую неделю
automation-at-time = В
automation-weekday = День
automation-condition = Только для задач, подходящих под
automation-condition-placeholder = Любая задача
automation-condition-hint = Запрос, как в списке: например, type:Bug priority:high. Оставьте пустым для любой задачи; правилу по расписанию он нужен, например is:open.
automation-actions = Затем
automation-add-action = Добавить действие
automation-action-kind = Действие
# $n counts the actions from 1.
automation-action-label = Действие { $n }
automation-action-remove = Убрать действие { $n }
automation-action-up = Переместить действие { $n } вверх
automation-action-down = Переместить действие { $n } вниз
automation-set-field = Поле
automation-value = Значение
automation-set-clear = Очистить
automation-set-date-hint = Дата или today, +3d, next mon
automation-label = Метка
automation-status = Статус
automation-text = Текст
automation-title = Название новой задачи
automation-template = По шаблону
automation-template-none = Без шаблона
automation-link = Связь
# $list lists the placeholders, already joined for the language.
automation-placeholders = В текстах можно использовать { $list }.
automation-save = Сохранить правило
automation-cancel = Отмена

## The dry run

automation-test = Проверить на задаче
automation-test-task = Ключ задачи
automation-test-run = Проверить
automation-test-note = Ничего не меняется.
automation-test-no-match = Задача не подходит под условие, поэтому правило не сработает.
automation-test-ok = Правило внесёт такие изменения:
automation-test-nothing = Правило ничего не изменит.
# $n counts the actions from 1.
automation-test-failed = Действие { $n } завершится сбоем:
automation-test-failed-rule = Правило завершится сбоем:
# $field is a field's name, $task a task key; $before and $after are values.
automation-test-change = { $task } · { $field }: { $before } → { $after }
automation-test-created = { $task } · создано: { $what }
automation-test-notice = Уведомление: { $text }
automation-test-empty = (пусто)

## History

activity-actor-automation = Правила
activity-entity-automation_rule = Правило автоматизации
# The chip beside a rule's name where it made a change or wrote a comment.
comment-automation = Правило автоматизации
