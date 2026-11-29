# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The calendar: a project's tasks by start and due date, a month or a week
# at a time. Dates arrive formatted for the locale.

## Toolbar

calendar-today = Сегодня
calendar-previous-month = Предыдущий месяц
calendar-next-month = Следующий месяц
calendar-previous-week = Предыдущая неделя
calendar-next-week = Следующая неделя
calendar-mode = Период календаря
calendar-mode-month = Месяц
calendar-mode-week = Неделя
calendar-query-label = Запрос-фильтр
calendar-query-placeholder = Фильтр, например: is:open label:bug
calendar-include-subprojects = С подпроектами

## Grid

# The grid's accessible name; $range is the month or the week on screen.
calendar-grid-label = Календарь, { $range }
calendar-keys-hint = Стрелки переходят между днями, Page Up и Page Down – между страницами. Enter переходит к задачам дня, а N добавляет задачу со сроком в этот день. На задаче Alt со стрелкой переносит её на другой день.
# A day's accessible name; $date is the full date.
calendar-day-label =
    { $count ->
        [0] { $date }, нет задач
        [1] { $date }, одна задача
        [one] { $date }, { $count } задача
        [few] { $date }, { $count } задачи
        [many] { $date }, { $count } задач
       *[other] { $date }, { $count } задачи
    }
calendar-day-today = { $date }, сегодня
# The tasks of a day that don't fit in the month.
calendar-more =
    { $count ->
       *[other] ещё +{ $count }
    }
# Begins with the button's text, calendar-more, so that the name holds what is on screen.
calendar-more-label =
    { $count ->
       *[other] ещё +{ $count } на { $date }: показать неделю
    }
# A task's accessible name: one day, or the days it runs.
calendar-task-day = { $key } { $title }, { $date }
calendar-task-days = { $key } { $title }, с { $from } по { $to }

## Quick add

# The "+" of a day, and the form it opens; $date is the full date.
calendar-add = Добавить задачу на { $date }
calendar-add-title = Новая задача со сроком { $date }
calendar-add-placeholder = Название задачи
calendar-add-confirm = Добавить

## Notes

calendar-moved = { $key } перенесена на { $date }
calendar-added = { $key } добавлена, срок { $date }
calendar-truncated = Показано { $shown } из { $total } задач этих дней. Сузьте запрос, чтобы увидеть остальные.
calendar-error = Не удалось прочитать задачи календаря: { $message }
calendar-status =
    { $count ->
        [0] На экране нет задач с датами
        [1] На экране одна задача
        [one] На экране { $count } задача
        [few] На экране { $count } задачи
        [many] На экране { $count } задач
       *[other] На экране { $count } задачи
    }
