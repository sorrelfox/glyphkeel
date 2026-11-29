# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## My work: one board for the work of every project, a column for each status category.

view-my-work = Моя работа
action-my-work = Моя работа
# The list of saved My work views under the sidebar's My work entry.
sidebar-my-work-views = Представления «Моей работы»
my-work-board-label = Моя работа во всех проектах
my-work-toolbar = Параметры «Моей работы»
# A column: a status category, whatever each project calls its statuses.
my-work-column = { $category ->
        [todo] К выполнению
        [in_progress] В работе
       *[done] Готово
    }
my-work-query-label = Фильтровать «Мою работу» запросом
my-work-query-placeholder = Фильтр: project:TM label:bug due<+7d
# The quick toggles, each a condition added to the query.
my-work-toggle-week = Срок на этой неделе
my-work-toggle-sprint = В активном спринте
my-work-toggle-high = Высокий приоритет
# The folder choice: which projects the board shows.
my-work-folder-label = Проекты: { $folder }
my-work-folder-all = Все проекты
# The saved views' choice with no view chosen.
my-work-view-none = Вся моя работа
my-work-view-default = Показывать первым при открытии «Моей работы»
# The status chooser when a project has several statuses in the column a card is dropped into.
my-work-choose = В какой статус проекта { $project } перенести { $key }?
my-work-move-to = Перенести в
my-work-move-done = { $key } перенесена в { $status }
my-work-move-refused = { $key } нельзя перенести в { $column }: в её проекте там нет статуса.
my-work-summary = { $total ->
        [one] { $total } задача
        [few] { $total } задачи
        [many] { $total } задач
       *[other] { $total } задачи
    }, открыто: { $open }
# Closed tasks of more than two weeks ago, which the Done column leaves out until asked.
my-work-show-older = { $count ->
        [one] Показать { $count } старую закрытую задачу
        [few] Показать { $count } старые закрытые задачи
        [many] Показать { $count } старых закрытых задач
       *[other] Показать { $count } старой закрытой задачи
    }
my-work-empty = Ничего не подходит. Очистите запрос или переключатели, чтобы увидеть больше.
