# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

# Status rules and rules for agents: the Rules tab of the project settings,
# and what the board, the list and the task panel say about them.

## Project settings › Rules

project-settings-rules = Правила
rules-intro = Правила статуса применяются к каждой задаче, которая в него переходит, кто бы её ни переместил: вы, командная строка или агент.
# The accessible name of one status's rules.
rules-status-label = Правила: { $name }
rules-count = { $count ->
        [0] Нет правил
        [1] Одно правило
        [one] { $count } правило
        [few] { $count } правила
        [many] { $count } правил
       *[other] { $count } правила
    }
rules-on-entry = Когда задача переходит в этот статус
rules-start_date-today = Поставить дату начала на сегодня, если её нет
rules-due_date-today = Поставить срок на сегодня, если его нет
rules-progress = Прогресс при переходе
rules-progress-keep = Не менять прогресс
# $value is a percentage, already formatted: "100 %".
rules-progress-to = Установить прогресс { $value }
rules-priority = Приоритет при переходе
rules-priority-keep = Не менять приоритет
# $value is the name of a priority: "High".
rules-priority-to = Установить приоритет: { $value }
rules-stop-timer = Остановить таймер и записать время
rules-release-claim = Снять закрепление задачи за агентом
# $name is the name of a custom field.
rules-custom-set = { $name } при переходе
rules-custom-keep = Не менять { $name }
# $value is an option of the field, or Yes or No.
rules-custom-set-to = { $name }: установить { $value }
rules-custom-today = { $name }: поставить сегодня, если пусто
rules-clear = Очищать при переходе
rules-required = Обязательно для перехода в статус
rules-read-only = Нельзя менять, пока задача в этом статусе
rules-agents-may-not-enter = Агенты не могут переводить задачи в этот статус
rules-agents-heading = Агенты
rules-agents-intro = Агенты подчиняются этим правилам наряду с правилами статусов. Вы — нет.
rules-agents-read-only = Поля, которые агенты не могут менять
toast-rules-changed = Правила изменены

## Task fields, as rules name them

rule-field-title = Название
rule-field-description = Описание
rule-field-type = Тип
rule-field-priority = Приоритет
rule-field-start_date = Дата начала
rule-field-due_date = Срок
rule-field-estimate = Оценка
rule-field-progress = Прогресс
rule-field-labels = Метки
rule-field-parent = Родительская задача
rule-field-fix_version = Версия
rule-field-custom = Настраиваемое поле

## The board, the list and the task panel

# $fields lists the missing fields, already joined for the language: "Estimate and Due date".
rule-missing = Сначала заполните: { $fields }
# On a lane during a drag, when the dragged card can't go there.
lane-rule-closed = { $name }: { $reason }
# Under the task panel's fields; $fields is already joined for the language.
panel-rule-read-only = { $count ->
        [one] В статусе { $status } это нельзя менять: { $fields }
        [few] В статусе { $status } это нельзя менять: { $fields }
        [many] В статусе { $status } это нельзя менять: { $fields }
       *[other] В статусе { $status } это нельзя менять: { $fields }
    }

## History

history-field-rules = Правила статусов
history-field-agent_rules = Правила для агентов
