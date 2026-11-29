# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Today: its sections and rows; and dates typed in words in the task panel.

## Sections

today-section-overdue = Просрочено
today-section-due-today = На сегодня
today-section-in-progress = В работе
today-section-reminders = Напоминания
today-section-claimed = Агенты в работе
today-section-recent = Изменено за последние сутки
today-section-timer = Таймер
today-more = { $count ->
    [one] Ещё { $count } задача не показана.
    [few] Ещё { $count } задачи не показаны.
    [many] Ещё { $count } задач не показано.
   *[other] Ещё { $count } задачи не показано.
  }

## Rows

today-due-today = Сегодня
today-reminder-note = { $time }: { $note }
today-claimed-by = { $agent }, до { $time }
today-changed-by = { $who }, { $time }
today-me = Я
today-timer-running = Идёт, { $elapsed }
today-timer-paused = На паузе, { $elapsed }

## Dates typed in words (task panel)

date-words-label = { $name } словами
date-words-placeholder = next fri, in 3d, dec 1
day-picker-hint = Введите день словами или выберите его.
# The words typed in a date field don't name a day.
day-picker-unknown = Это не дата. Попробуйте next fri, +3d или 2026-12-01.
day-picker-previous-month = Предыдущий месяц
day-picker-next-month = Следующий месяц
day-picker-today = Сегодня
day-picker-clear = Очистить
