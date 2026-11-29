# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Sprints: the sprints page, the task panel's sprint and the burndown

view-sprints = Спринты

sprint-state-planned = Запланирован
sprint-state-active = Активен
sprint-state-closed = Завершён

## The task panel's sprint

prop-sprint = Спринт
prop-sprint-value = Спринт: { $value }
# The sprint picker's name when the sprint runs or has ended: its name, then its state (Active, Completed).
prop-sprint-value-state = Спринт: { $value } { $state }
prop-sprint-active = { $name } (активен)
prop-sprint-loading = Загрузка спринтов…
prop-sprint-none-open = Нет запланированных или активных спринтов
prop-sprint-clear = Бэклог
history-field-sprint = Спринт
history-sprint-gone = удалённый спринт
activity-entity-sprint = Спринт

## The board's and the list's sprint filters

filter-sprint = Спринт
filter-sprint-backlog = Бэклог (без спринта)
list-field-sprint = Спринт
list-sprint = Спринт
list-sprint-button = Спринт: { $sprint }
list-sprint-active = Активный спринт
list-sprint-backlog = Бэклог
list-sprint-any = Любой спринт

## The sprints page

sprints-title = Спринты проекта { $project }
sprints-new = Новый спринт
sprints-default-name = Спринт { $number }
sprints-show-closed = { $count ->
        [0] Показать завершённые спринты
       *[other] Показать завершённые спринты ({ $count })
    }
sprints-error = Не удалось прочитать спринты: { $message }
sprints-empty = Спринтов пока нет. Спринт — это короткий фиксированный отрезок времени с целью: запланируйте его, перенесите в него задачи из бэклога и начните.
sprints-backlog = Бэклог
sprints-backlog-count = { $count ->
        [0] Нет открытых задач вне спринтов
        [1] Одна открытая задача вне спринтов
        [one] { $count } открытая задача вне спринтов
        [few] { $count } открытые задачи вне спринтов
        [many] { $count } открытых задач вне спринтов
       *[other] { $count } открытой задачи вне спринтов
    }
sprints-tasks-of = Задачи спринта { $name }
sprints-drop-here = Задач нет. Перетащите задачи сюда или выберите их и нажмите «Переместить в».
sprints-chosen = { $count ->
        [1] Выбрана одна задача
        [one] Выбрана { $count } задача
        [few] Выбрано { $count } задачи
        [many] Выбрано { $count } задач
       *[other] Выбрано { $count } задачи
    }
sprints-move-to = Переместить в
sprints-clear-choice = Снять выбор
sprints-moved = { $count ->
        [1] Одна задача перемещена в { $name }.
        [one] { $count } задача перемещена в { $name }.
        [few] { $count } задачи перемещены в { $name }.
        [many] { $count } задач перемещено в { $name }.
       *[other] { $count } задачи перемещено в { $name }.
    }
sprints-moved-backlog = { $count ->
        [1] Одна задача перемещена в бэклог.
        [one] { $count } задача перемещена в бэклог.
        [few] { $count } задачи перемещены в бэклог.
        [many] { $count } задач перемещено в бэклог.
       *[other] { $count } задачи перемещено в бэклог.
    }
sprints-starts = Начало { $date }
sprints-ends = Конец { $date }
sprints-no-dates = Без дат
sprints-size = { $count ->
        [1] Одна задача, оценка { $estimate }
        [one] { $count } задача, оценка { $estimate }
        [few] { $count } задачи, оценка { $estimate }
        [many] { $count } задач, оценка { $estimate }
       *[other] { $count } задачи, оценка { $estimate }
    }
sprints-progress-label = Ход спринта { $name }
sprints-progress = Закрыто { $closed } из { $total } ({ $percent })
sprints-details = { $count ->
        [1] Диаграмма сгорания и одна задача
        [one] Диаграмма сгорания и { $count } задача
        [few] Диаграмма сгорания и { $count } задачи
        [many] Диаграмма сгорания и { $count } задач
       *[other] Диаграмма сгорания и { $count } задачи
    }
sprints-menu = Ещё: { $name }
sprints-edit = Изменить
sprints-delete = Удалить спринт
sprints-start = Начать спринт
sprints-start-named = Начать спринт { $name }
sprints-start-blocked = Начать спринт { $name }: сначала завершите активный спринт
sprints-complete = Завершить спринт
sprints-complete-named = Завершить спринт { $name }

## Sprint dialogs

sprints-new-title = Новый спринт
sprints-edit-title = Изменить { $name }
sprints-field-name = Название
sprints-field-goal = Цель
sprints-field-start = Дата начала
sprints-field-end = Дата окончания
sprints-create = Создать спринт
sprints-save = Сохранить
sprints-created = Спринт { $name } запланирован.
sprints-changed = Спринт { $name } изменён.
sprints-start-title = Начать { $name }
sprints-start-body = { $count ->
        [0] В спринте пока нет задач; их можно добавить, когда он начнётся.
        [1] Спринт начинается с одной задачей.
        [one] Спринт начинается с { $count } задачей.
        [few] Спринт начинается с { $count } задачами.
        [many] Спринт начинается с { $count } задачами.
       *[other] Спринт начинается с { $count } задачи.
    }
sprints-started = Спринт { $name } начат.
sprints-complete-title = Завершить { $name }
sprints-complete-body = { $open ->
        [0] Все задачи спринта закрыты ({ $closed }).
        [1] Одна задача ещё открыта; закрыто: { $closed }.
        [one] { $open } задача ещё открыта; закрыто: { $closed }.
        [few] { $open } задачи ещё открыты; закрыто: { $closed }.
        [many] { $open } задач ещё открыто; закрыто: { $closed }.
       *[other] { $open } задачи ещё открыто; закрыто: { $closed }.
    }
sprints-complete-move = Перенести открытые задачи в
sprints-completed = Спринт { $name } завершён.
sprints-delete-title = Удалить { $name }?
sprints-delete-body = { $count ->
        [0] В спринте нет задач. «Отменить» вернёт его.
        [1] Его единственная задача вернётся в бэклог. «Отменить» вернёт обоих.
        [one] Его { $count } задача вернётся в бэклог. «Отменить» вернёт всё.
        [few] Его { $count } задачи вернутся в бэклог. «Отменить» вернёт всё.
        [many] Его { $count } задач вернутся в бэклог. «Отменить» вернёт всё.
       *[other] Его { $count } задачи вернутся в бэклог. «Отменить» вернёт всё.
    }
sprints-deleted = Спринт { $name } удалён.

## The burndown

burndown-heading = Диаграмма сгорания
burndown-title = Диаграмма сгорания: { $name }
burndown-unit = Мера
burndown-unit-tasks = Задачи
burndown-unit-estimate = Оценка
burndown-error = Не удалось прочитать диаграмму сгорания: { $message }
burndown-empty = Пока нечего показать.
burndown-summary-active = Открыто { $open } из { $total }; { $days ->
        [0] спринт заканчивается сегодня или уже закончился.
        [1] остался один день.
        [one] остался { $days } день.
        [few] осталось { $days } дня.
        [many] осталось { $days } дней.
       *[other] осталось { $days } дня.
    }
burndown-summary-closed = Когда спринт завершили, было открыто { $open } из { $total }.
burndown-day = { $date }: открыто { $open } из { $total }; идеал { $ideal }.
burndown-day-ahead = { $date }: ещё впереди; идеал { $ideal }.
burndown-legend-remaining = Ещё открыто
burndown-legend-ideal = Идеал
burndown-legend-scope = Вся работа спринта
# The column of days in the burndown's table.
burndown-day-column = День

## Velocity and burn-up from the sprints page

sprints-velocity = Скорость
# $planned and $average are amounts of work, formatted; $over is yes when more is planned than the average.
sprints-plan-hint = { $over ->
    [yes] Запланировано: { $planned } · средняя скорость: { $average } (больше обычного)
   *[no] Запланировано: { $planned } · средняя скорость: { $average }
}
burnup-open = Диаграмма выполнения
# $name is the sprint's name.
burnup-open-named = Диаграмма выполнения: { $name }
