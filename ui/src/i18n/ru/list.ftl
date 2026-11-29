# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The task list: its query field, conditions, saved views, table, bulk bar
# and export. The messages about mistakes in a query come from the engine's
# own message file.

## Query field and conditions

list-query-label = Запрос фильтра
list-query-placeholder = Фильтр, например: is:open due<+7d label:bug sort:due
list-conditions = Условия
list-add-condition = Добавить условие
list-advanced = Расширенный запрос · текстом
list-chip-remove = Удалить условие: { $condition }
list-chip-text = Текст содержит { $values }
list-chip-was = { $field }: было { $values }
list-chip-was-not = { $field }: никогда не было { $values }
list-chip-changed =
    { $op ->
        [lt] { $field }: изменено до { $values }
        [le] { $field }: изменено до { $values } включительно
        [gt] { $field }: изменено после { $values }
        [ge] { $field }: изменено с { $values }
       *[is] { $field }: изменено { $values }
    }
list-chip-changed-not =
    { $op ->
        [lt] { $field }: не менялось до { $values }
        [le] { $field }: не менялось до { $values } включительно
        [gt] { $field }: не менялось после { $values }
        [ge] { $field }: не менялось с { $values }
       *[is] { $field }: не менялось { $values }
    }
list-chip-changed-any = Изменено: { $values }
list-chip-changed-any-not = Не изменено: { $values }
list-chip-changed-by = Изменил: { $values }
list-chip-changed-by-not = Не изменял: { $values }
list-chip-is = { $field }: { $values }
list-chip-is-not = { $field }: не { $values }
list-chip-lt = { $field }: до { $values }
list-chip-le = { $field }: до { $values } включительно
list-chip-gt = { $field }: после { $values }
list-chip-ge = { $field }: с { $values }
list-chip-not-lt = { $field }: не до { $values }
list-chip-not-le = { $field }: не до { $values } включительно
list-chip-not-gt = { $field }: не после { $values }
list-chip-not-ge = { $field }: не с { $values }

list-field-key = Ключ
list-field-project = Проект
list-field-title = Название
list-field-text = Текст
list-field-description = Описание
list-field-comment = Комментарий
list-field-status = Статус
list-field-category = Категория
list-field-type = Тип
list-field-priority = Приоритет
list-field-label = Метка
list-field-parent = Родитель
list-field-start = Начало
list-field-due = Срок
list-field-created = Создана
list-field-updated = Обновлена
list-field-closed = Закрыта
list-field-estimate = Оценка
list-field-spent = Затрачено
list-field-remaining = Осталось
list-field-progress = Прогресс
list-field-is = Задача

## Filter banner and status bar

list-filtered = Отфильтровано: { $count } из { $total ->
    [one] { $total } задачи
    [few] { $total } задач
    [many] { $total } задач
   *[other] { $total } задачи
  }
list-status-filtered = { $count } из { $total ->
    [one] { $total } задачи
    [few] { $total } задач
    [many] { $total } задач
   *[other] { $total } задачи
  }
list-clear-filter = Сбросить фильтр
list-include-subprojects = С подпроектами
list-empty = Здесь пока нет задач.
list-empty-filtered = Нет задач, подходящих под фильтр.

## Saved views

list-views = Представления
list-view-button = Представление: { $name }. Сменить
list-view-none = Все задачи
list-view-default-name = { $name } (основное)
list-views-project = Этот проект
list-views-workspace = Все проекты
list-view-changed = Изменено после сохранения
list-view-save = Сохранить
list-view-save-as = Сохранить как…
list-view-rename = Переименовать…
list-view-make-default = Сделать основным
list-view-undefault = Больше не основное
list-view-delete = Удалить представление
list-view-save-title = Сохранить представление
list-view-rename-title = Переименовать представление
list-view-save-confirm = Сохранить
list-view-rename-confirm = Переименовать
list-view-name = Название
list-view-for = Для
list-view-for-project = Этот проект
list-view-for-workspace = Все проекты
list-view-default = Показывать первым при открытии списка
list-view-created = Представление «{ $name }» сохранено
list-view-saved = Представление «{ $name }» изменено
list-view-renamed = Представление переименовано в «{ $name }»
list-view-deleted = Представление «{ $name }» удалено

## Table

list-table-label = Задачи
list-columns = Колонки
list-column-key = Ключ
list-column-title = Название
list-column-project = Проект
list-column-type = Тип
list-column-status = Статус
list-column-priority = Приоритет
list-column-labels = Метки
list-column-version = Версия
list-column-sprint = Спринт
list-column-start = Начало
list-column-due = Срок
list-column-estimate = Оценка
list-column-spent = Затрачено
list-column-remaining = Осталось
list-column-progress = Прогресс
list-column-created = Создана
list-column-updated = Обновлена
list-sort-by = Сортировать по: { $column }
list-sorted-ascending = Ключ сортировки { $position }, по возрастанию. Щелчок с Shift добавляет ключ сортировки.
list-sorted-descending = Ключ сортировки { $position }, по убыванию. Щелчок с Shift добавляет ключ сортировки.
list-sort-position = { $position }
list-resize-column = Ширина: { $column }
list-select-all = Выбрать все
list-select-task = Выбрать { $key }
list-blocked = Заблокирована
list-none = Нет
list-totals = { $count ->
    [one] { $count } задача
    [few] { $count } задачи
    [many] { $count } задач
   *[other] { $count } задачи
  }, открыто: { $open }
list-edit-title = Название { $key }
list-edit-status = Статус { $key }: { $value }. Изменить
list-edit-priority = Приоритет { $key }: { $value }. Изменить
list-edit-due = Срок { $key }
list-edit-due-value = Срок { $key }: { $value }. Изменить

## Groups

list-group = Группировка
list-group-button = Группировка: { $grouping }. Изменить
list-group-by-none = Нет
list-group-by-status = Статус
list-group-by-priority = Приоритет
list-group-by-label = Метка
list-group-by-parent = Родитель
list-group-by-due_week = Неделя срока
list-group-by-project = Проект
list-group-none-label = Без метки
# Grouped by a custom field: the group of tasks without a value; $field is the field's name.
list-group-none-field = { $field }: не задано
list-group-none-parent = Без родителя
list-group-none-due_week = Без срока
# A parent task or a project: its key, then its title or name.
list-group-titled = { $key } · { $title }
# $day is the week's first day, formatted for the locale.
list-group-week = Неделя с { $day }
list-group-count = { $count }

## Selection and bulk changes

list-selected = Выбрано: { $count }
list-bulk-label = Изменить выбранные задачи
list-bulk-status = Статус…
list-bulk-priority = Приоритет…
list-bulk-add-label = Добавить метку…
list-bulk-remove-label = Снять метку…
list-bulk-move = В проект…
list-bulk-clear = Снять выбор
list-bulk-summary-status = Статус: { $value }
list-bulk-summary-priority = Приоритет: { $value }
list-bulk-summary-add-label = Добавить метку { $value }
list-bulk-summary-remove-label = Снять метку { $value }
# A custom field: its name is the person's own words.
list-bulk-field = Задать поле…
list-bulk-field-set = Просмотр
list-bulk-field-clear = Очистить
list-bulk-summary-field = { $field }: { $value }
list-bulk-summary-field-clear = Очистить: { $field }
list-bulk-preview = { $change } · { $count ->
    [one] изменится { $count } задача из { $total }
    [few] изменятся { $count } задачи из { $total }
    [many] изменятся { $count } задач из { $total }
   *[other] изменится { $count } задачи из { $total }
  }
list-bulk-apply = { $count ->
    [one] Изменить { $count } задачу
    [few] Изменить { $count } задачи
    [many] Изменить { $count } задач
   *[other] Изменить { $count } задачи
  }
list-bulk-done = { $count ->
    [one] Изменена { $count } задача
    [few] Изменены { $count } задачи
    [many] Изменено { $count } задач
   *[other] Изменено { $count } задачи
  }

## Export

list-export = Экспорт
list-export-csv = Экспорт в CSV
list-export-json = Экспорт в JSON
list-exported = { $count ->
    [one] Экспортирована { $count } задача
    [few] Экспортированы { $count } задачи
    [many] Экспортировано { $count } задач
   *[other] Экспортировано { $count } задачи
  }

# The line at the end of each group of the list that adds a task with the
# group's value (its status, priority, label, parent, due week or project).
list-group-add = Добавить задачу
list-group-add-to = Добавить задачу в { $group }
list-group-add-title = Название новой задачи
list-group-add-title-in = Название новой задачи в { $group }
list-group-added = { $key } добавлена в { $group }

## Help on each query field, shown beside it in the field's completion list.
## The examples are query text and stay as they are.

query-help-key = Задача по ключу. Например: key:TM-41
query-help-project = Задачи проекта вместе с подпроектами. Например: project:TM
query-help-title = Слова в названии. Например: title:login
query-help-text = Слова в названии или описании. Например: text:"time zone"
query-help-description = Слова в описании. Например: description:crash
query-help-comment = Слова в комментариях. Например: comment:agreed
query-help-status = Статус по названию. Например: status:"In progress" или status!=Done
query-help-category = Вид статуса: todo, in_progress, done или cancelled; open или closed. Например: category:done
query-help-type = Тип задачи по названию. Например: type:Bug
query-help-priority = Приоритет, от none до urgent; сравнивается в этом порядке. Например: priority>=high
query-help-label = Задачи с меткой или без меток. Например: label:bug или label:none
query-help-version = Версия, на которую запланирована задача. Например: version:1.0
query-help-sprint = Спринт задачи; active – текущий. Например: sprint:active
query-help-parent = Непосредственная родительская задача. Например: parent:TM-12
query-help-under = Все задачи под задачей, на любой глубине. Например: under:TM-12
query-help-blocks = Задачи, блокирующие указанную. Например: blocks:TM-7
query-help-blocked-by = Задачи, заблокированные указанной. Например: blocked-by:TM-7
query-help-relates = Задачи, связанные с указанной. Например: relates:TM-7
query-help-duplicates = Задачи, дублирующие указанную. Например: duplicates:TM-7
query-help-start = Дата начала: дата, today или число дней от сегодня. Например: start<=today
query-help-due = Срок: дата, today или число дней от сегодня. Например: due<+7d
query-help-during = Задачи, чьи даты пересекаются с днём или периодом. Например: during:2026-11-01..2026-11-30
query-help-created = Когда задача создана. Например: created>-7d
query-help-edited = Когда последний раз менялся текст задачи. Например: edited>-3d
query-help-updated = Когда последний раз что-либо менялось в задаче. Например: updated>-1d
query-help-closed = Когда задача закрыта. Например: closed>-30d
query-help-estimate = Оценка в виде длительности. Например: estimate>2h
query-help-spent = Записанное время. Например: spent>=1h
query-help-remaining = Оценка минус записанное время. Например: remaining>0
query-help-progress = Доля выполненного, от 0 до 100. Например: progress<50
query-help-author = Кто создал задачу: me, agent или имя агента. Например: author:me
query-help-claimed = Задачи, которые взял агент. Например: claimed:any
query-help-comments = Число комментариев. Например: comments>0
query-help-files = Число прикреплённых файлов. Например: files>0
query-help-subtasks = Число подзадач. Например: subtasks>0
query-help-has = Задачи, у которых что-то есть: описание, файлы, комментарии… Например: has:files
query-help-is = Состояние: open, closed, blocked или unscheduled. Например: is:open
query-help-was = Значение, которое у задачи когда-либо было. Например: was:status:Review
query-help-changed = Изменившееся поле и когда. Например: changed:due>-7d
query-help-changed-by = Кто менял задачу: me, agent или имя агента. Например: changed-by:agent
query-help-sort = Порядок результатов; минус сортирует в обратную сторону. Например: sort:-priority,due
