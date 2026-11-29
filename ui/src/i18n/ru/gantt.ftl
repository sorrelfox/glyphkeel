# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The Gantt chart: a project's tasks as bars on a timeline, with a table of
# their dates beside it. Dates arrive formatted for the locale.

## Toolbar

gantt-zoom = Масштаб
gantt-zoom-day = День
gantt-zoom-week = Неделя
gantt-zoom-month = Месяц
gantt-zoom-quarter = Квартал
gantt-today = Сегодня
gantt-earlier = Раньше
gantt-later = Позже
gantt-query-label = Запрос фильтра
gantt-query-placeholder = Фильтр, например: is:open label:release
gantt-include-subprojects = С подпроектами
gantt-move-dependents = Сдвигать и зависимые
gantt-group = Группировка
gantt-group-button = Группировка: { $grouping }
gantt-group-by-parent = Родитель
gantt-group-by-label = Метка
gantt-group-by-status = Статус
gantt-group-by-claim = Кем занята
gantt-group-by-none = Нет
# Highlights the tasks that decide the end date.
gantt-critical-path = Критический путь
gantt-critical-summary =
    { $count ->
        [0] Критических задач нет: план может завершиться { $finish }, раньше { $end }.
        [1] Одна критическая задача. План может завершиться { $finish }; критический путь отсчитывается назад от { $end }.
        [one] { $count } критическая задача. План может завершиться { $finish }; критический путь отсчитывается назад от { $end }.
        [few] { $count } критические задачи. План может завершиться { $finish }; критический путь отсчитывается назад от { $end }.
        [many] { $count } критических задач. План может завершиться { $finish }; критический путь отсчитывается назад от { $end }.
       *[other] { $count } критической задачи. План может завершиться { $finish }; критический путь отсчитывается назад от { $end }.
    }{ $left ->
        [0] {""}
        [1] {" "}У одной задачи нет ни дат, ни оценки, и она не учтена.
        [one] {" "}У { $left } задачи нет ни дат, ни оценки, и она не учтена.
        [few] {" "}У { $left } задач нет ни дат, ни оценки, и они не учтены.
        [many] {" "}У { $left } задач нет ни дат, ни оценки, и они не учтены.
       *[other] {" "}У { $left } задачи нет ни дат, ни оценки, и они не учтены.
    }
# A baseline is a saved copy of the plan's dates, to compare the plan with.
activity-entity-baseline = Базовый план
gantt-baseline = Базовый план
gantt-baseline-button = Базовый план: { $name }
gantt-baseline-none = Нет
gantt-baseline-save = Сохранить базовый план…
gantt-baseline-show-label = Показать
gantt-baseline-show-none = Нет
gantt-baseline-show =
    { $tasks ->
        [1] { $name } (одна задача)
        [one] { $name } ({ $tasks } задача)
        [few] { $name } ({ $tasks } задачи)
        [many] { $name } ({ $tasks } задач)
       *[other] { $name } ({ $tasks } задачи)
    }
gantt-baseline-save-title = Сохранить базовый план
gantt-baseline-rename = Переименовать показанный базовый план…
gantt-baseline-delete = Удалить показанный базовый план…
gantt-baseline-rename-title = Переименовать базовый план
gantt-baseline-rename-button = Переименовать
gantt-baseline-renamed = Базовый план переименован в «{ $name }».
gantt-baseline-delete-title = Удалить базовый план «{ $name }»?
gantt-baseline-delete-body =
    { $count ->
        [1] Сохранённые в нём даты одной задачи будут удалены; сама задача не изменится. Отмена вернёт базовый план.
        [one] Сохранённые в нём даты { $count } задачи будут удалены; сами задачи не изменятся. Отмена вернёт базовый план.
        [few] Сохранённые в нём даты { $count } задач будут удалены; сами задачи не изменятся. Отмена вернёт базовый план.
        [many] Сохранённые в нём даты { $count } задач будут удалены; сами задачи не изменятся. Отмена вернёт базовый план.
       *[other] Сохранённые в нём даты { $count } задачи будут удалены; сами задачи не изменятся. Отмена вернёт базовый план.
    }
gantt-baseline-delete-button = Удалить базовый план
gantt-baseline-deleted = Базовый план «{ $name }» удалён.
gantt-baseline-save-about = Дата начала и срок каждой задачи с датами в этом проекте сохраняются под этим именем, чтобы позже сравнить с ними план.
gantt-baseline-name = Название
gantt-baseline-default-name = План на { $date }
gantt-baseline-save-button = Сохранить
gantt-baseline-saved =
    { $count ->
        [1] Базовый план «{ $name }» сохранён с одной задачей.
        [one] Базовый план «{ $name }» сохранён: { $count } задача.
        [few] Базовый план «{ $name }» сохранён: { $count } задачи.
        [many] Базовый план «{ $name }» сохранён: { $count } задач.
       *[other] Базовый план «{ $name }» сохранён: { $count } задачи.
    }
gantt-baseline-removed =
    { $count ->
        [1] Одной задачи из «{ $name }» больше нет в плане
        [one] { $count } задачи из «{ $name }» больше нет в плане
        [few] { $count } задач из «{ $name }» больше нет в плане
        [many] { $count } задач из «{ $name }» больше нет в плане
       *[other] { $count } задачи из «{ $name }» больше нет в плане
    }
gantt-baseline-removed-deleted = { $key } { $title }, { $dates }: удалена
gantt-baseline-removed-undated = { $key } { $title }, { $dates }: здесь больше нет дат
gantt-baseline-removed-more =
    { $count ->
        [1] и ещё одна
        [one] и ещё { $count }
        [few] и ещё { $count }
        [many] и ещё { $count }
       *[other] и ещё { $count }
    }
gantt-export = Экспорт
gantt-export-png = Изображение PNG
gantt-export-print = Печать или PDF
# In the Save view dialog, when the view belongs to the Gantt chart.
gantt-view-default = Показывать первым при открытии диаграммы

## Milestones: the project's list of them, beside the chart

gantt-milestones = Вехи
gantt-milestones-none = В этом проекте пока нет вех. Веха – это задача с типом работы «веха».
gantt-milestone-no-date = Без даты

## Table

gantt-label = Диаграмма Ганта
gantt-col-key = Ключ
gantt-col-title = Название
gantt-col-start = Начало
gantt-col-due = Срок
gantt-col-progress = %
gantt-col-progress-label = Прогресс
# Working days a task can slip without moving the end date.
gantt-col-slack = Резерв
# How many days later a task ends than in the baseline.
gantt-col-slip = Сдвиг
# In the slip column: the task was added after the baseline was saved.
gantt-new = Новая
# The agent session working on the task, while its claim lasts.
gantt-col-claim = Кем занята
gantt-claim-until = Занята агентом { $agent } до { $until }
# The handle between the table and the timeline, and between two columns.
gantt-resize-table = Ширина таблицы
gantt-resize-column = Ширина колонки { $column }
gantt-unscheduled =
    { $count ->
        [1] Без дат: одна задача
        [one] Без дат: { $count } задача
        [few] Без дат: { $count } задачи
        [many] Без дат: { $count } задач
       *[other] Без дат: { $count } задачи
    }
gantt-keys-hint = Вверх и вниз – переход между задачами, влево и вправо – свернуть и развернуть. Alt со стрелкой сдвигает задачу на день; с Shift – меняет срок. F2 – изменить дату начала, Shift F2 – срок. L начинает зависимость, Enter на другой задаче завершает её или удаляет, если она уже есть. Enter открывает задачу. Плюс и минус меняют масштаб.
gantt-expand = Развернуть { $key }
gantt-collapse = Свернуть { $key }
gantt-edit-start = Дата начала { $key }
gantt-edit-due = Срок { $key }
gantt-edit-start-value = Дата начала { $key }: { $value }
gantt-edit-due-value = Срок { $key }: { $value }
gantt-none = Нет
gantt-progress = { NUMBER($percent, style: "percent") }
# A task's row as screen readers read it.
gantt-row-dates = { $key } { $title }, с { $from } по { $to }, выполнено { $progress }
gantt-row-due = { $key } { $title }, срок { $due }, выполнено { $progress }
gantt-row-start = { $key } { $title }, начало { $start }, без срока
gantt-row-unscheduled = { $key } { $title }, без дат
gantt-row-closed = { $row }, закрыта
gantt-row-claimed = { $row }, занята агентом { $agent }
gantt-drag-unscheduled = Перетащите { $key } на шкалу времени, чтобы задать даты
gantt-row-behind = { $row }, отстаёт от графика
gantt-row-read-only =
    { $reason ->
       *[archived_project] { $row }, только чтение: проект в архиве
    }
# Group rows when the chart is grouped by label or by status.
gantt-group-label =
    { $count ->
        [1] { $name }: одна задача
        [one] { $name }: { $count } задача
        [few] { $name }: { $count } задачи
        [many] { $name }: { $count } задач
       *[other] { $name }: { $count } задачи
    }
gantt-group-no-label =
    { $count ->
        [1] Без метки: одна задача
        [one] Без метки: { $count } задача
        [few] Без метки: { $count } задачи
        [many] Без метки: { $count } задач
       *[other] Без метки: { $count } задачи
    }
gantt-group-status =
    { $count ->
        [1] { $name }: одна задача
        [one] { $name }: { $count } задача
        [few] { $name }: { $count } задачи
        [many] { $name }: { $count } задач
       *[other] { $name }: { $count } задачи
    }
# Group rows when the chart is grouped by the agent session that claimed the tasks.
gantt-group-claim =
    { $count ->
        [1] { $agent }: одна задача
        [one] { $agent }: { $count } задача
        [few] { $agent }: { $count } задачи
        [many] { $agent }: { $count } задач
       *[other] { $agent }: { $count } задачи
    }
gantt-group-unclaimed =
    { $count ->
        [1] Без агента: одна задача
        [one] Без агента: { $count } задача
        [few] Без агента: { $count } задачи
        [many] Без агента: { $count } задач
       *[other] Без агента: { $count } задачи
    }

## Timeline notes

gantt-overdue-by =
    { $days ->
        [1] Просрочена на один день
        [one] Просрочена на { $days } день
        [few] Просрочена на { $days } дня
        [many] Просрочена на { $days } дней
       *[other] Просрочена на { $days } дня
    }
gantt-no-deadline = Без срока
# A bar whose time has passed further than its work: both are percentages.
gantt-behind = Отстаёт от графика: выполнено { $done }, прошло { $expected } времени
gantt-problems =
    { $count ->
        [1] Одна проблема
        [one] { $count } проблема
        [few] { $count } проблемы
        [many] { $count } проблем
       *[other] { $count } проблемы
    }
gantt-edit-dependency =
    { $days ->
        [0] Зависимость { $from } → { $to }: задать задержку или удалить
        [one] Зависимость { $from } → { $to }, задержка { $days } день: изменить или удалить
        [few] Зависимость { $from } → { $to }, задержка { $days } дня: изменить или удалить
        [many] Зависимость { $from } → { $to }, задержка { $days } дней: изменить или удалить
       *[other] Зависимость { $from } → { $to }, задержка { $days } дня: изменить или удалить
    }
gantt-dependency-title = { $from } блокирует { $to }
gantt-dependency-remove = Удалить зависимость
gantt-dependency-save = Сохранить
gantt-lag-about = { $to } может начаться только после завершения { $from } и истечения задержки.
gantt-lag-label = Задержка в днях
gantt-lag-short =
    { $days ->
        [one] +{ $days } день
        [few] +{ $days } дня
        [many] +{ $days } дней
       *[other] +{ $days } дня
    }
gantt-lag-set =
    { $days ->
        [0] { $from } → { $to }: без задержки
        [one] { $from } → { $to }: задержка { $days } день
        [few] { $from } → { $to }: задержка { $days } дня
        [many] { $from } → { $to }: задержка { $days } дней
       *[other] { $from } → { $to }: задержка { $days } дня
    }
# The tooltip while dragging: the new dates.
gantt-drag-dates = { $from } – { $to }
gantt-drag-day = { $date }
# With "Also move dependents" on, how many tasks a drop may move later at most.
gantt-drag-dependents =
    { $count ->
        [1] Может сдвинуть одну зависимую задачу
        [one] Может сдвинуть до { $count } зависимой задачи
        [few] Может сдвинуть до { $count } зависимых задач
        [many] Может сдвинуть до { $count } зависимых задач
       *[other] Может сдвинуть до { $count } зависимой задачи
    }
# With "Also move dependents" on, the tasks the engine says a drop would move.
gantt-drag-will-move =
    { $count ->
        [0] Зависимые задачи не сдвинутся
        [1] Сдвинет одну зависимую задачу
        [one] Сдвинет { $count } зависимую задачу
        [few] Сдвинет { $count } зависимые задачи
        [many] Сдвинет { $count } зависимых задач
       *[other] Сдвинет { $count } зависимой задачи
    }
gantt-quarter = { $quarter } кв.

## Announcements and notes

gantt-moved-dates = { $key } теперь с { $from } по { $to }
gantt-moved-day = { $key } теперь на { $date }
gantt-moved-with-dependents =
    { $count ->
        [1] { $key } и одна зависимая задача сдвинуты
        [one] { $key } и { $count } зависимая задача сдвинуты
        [few] { $key } и { $count } зависимые задачи сдвинуты
        [many] { $key } и { $count } зависимых задач сдвинуты
       *[other] { $key } и { $count } зависимой задачи сдвинуты
    }
gantt-scheduled = { $key } запланирована на { $date }
gantt-link-start = Зависимость от { $key }: перейдите к блокируемой задаче и нажмите Enter. Escape – отмена.
gantt-link-made = { $from } теперь блокирует { $to }
gantt-link-removed = { $from } больше не блокирует { $to }
gantt-link-cancelled = Зависимость не создана
gantt-zoomed =
    { $zoom ->
        [day] Масштаб: дни
        [week] Масштаб: недели
        [month] Масштаб: месяцы
       *[quarter] Масштаб: кварталы
    }
gantt-error = Не удалось прочитать график: { $message }
gantt-empty = Нет подходящих задач – ни с датами, ни без них.
# Shown above the chart when there are more tasks without dates than the Unscheduled group lists.
gantt-undated-more =
    { $count ->
        [1] У одной задачи нет дат; в группе «Без дат» показано { $listed }.
        [one] У { $count } задачи нет дат; в группе «Без дат» показаны первые { $listed }.
        [few] У { $count } задач нет дат; в группе «Без дат» показаны первые { $listed }.
        [many] У { $count } задач нет дат; в группе «Без дат» показаны первые { $listed }.
       *[other] У { $count } задачи нет дат; в группе «Без дат» показаны первые { $listed }.
    }
gantt-undated-show = Показать их в списке
gantt-status =
    { $scheduled ->
        [one] С датами: { $scheduled }
        [few] С датами: { $scheduled }
        [many] С датами: { $scheduled }
       *[other] С датами: { $scheduled }
    }, { $unscheduled ->
        [one] без дат: { $unscheduled }
        [few] без дат: { $unscheduled }
        [many] без дат: { $unscheduled }
       *[other] без дат: { $unscheduled }
    }
gantt-status-overdue =
    { $count ->
        [one] Просрочена: { $count }
        [few] Просрочены: { $count }
        [many] Просрочено: { $count }
       *[other] Просрочено: { $count }
    }
gantt-touch-read-only = На сенсорном экране только чтение: меняйте даты в задаче.
gantt-read-only =
    { $reason ->
       *[archived_project] { $key } нельзя изменить: проект в архиве.
    }

## Export

# The heading of a printed chart or a picture of it.
gantt-export-title = { $project }: { $range }
# The suggested file name of a picture of the chart; keep the extension .png.
gantt-export-file = { $project } диаграмма Ганта { $date }.png
gantt-exported = Диаграмма сохранена как { $file }
gantt-export-failed = Не удалось создать изображение диаграммы; возможно, оно слишком большое. Попробуйте более крупный масштаб.

## Critical path and baselines, in a row's name and a bar's tooltip

gantt-row-critical =
    { $sign ->
        [early] { $row }, критическая, { $days ->
            [1] отставание на один рабочий день
            [one] отставание на { $days } рабочий день
            [few] отставание на { $days } рабочих дня
            [many] отставание на { $days } рабочих дней
           *[other] отставание на { $days } рабочего дня
        }
       *[other] { $row }, критическая
    }
gantt-row-slack =
    { $days ->
        [1] { $row }, резерв один рабочий день
        [one] { $row }, резерв { $days } рабочий день
        [few] { $row }, резерв { $days } рабочих дня
        [many] { $row }, резерв { $days } рабочих дней
       *[other] { $row }, резерв { $days } рабочего дня
    }
gantt-row-slip =
    { $sign ->
        [late] { $days ->
            [1] { $row }, на один день позже базового плана
            [one] { $row }, на { $days } день позже базового плана
            [few] { $row }, на { $days } дня позже базового плана
            [many] { $row }, на { $days } дней позже базового плана
           *[other] { $row }, на { $days } дня позже базового плана
        }
        [early] { $days ->
            [1] { $row }, на один день раньше базового плана
            [one] { $row }, на { $days } день раньше базового плана
            [few] { $row }, на { $days } дня раньше базового плана
            [many] { $row }, на { $days } дней раньше базового плана
           *[other] { $row }, на { $days } дня раньше базового плана
        }
       *[other] { $row }, как в базовом плане
    }
gantt-row-new = { $row }, новая после базового плана
gantt-tip-critical =
    { $sign ->
        [early] { $days ->
            [1] Критическая: отставание от даты завершения на один рабочий день
            [one] Критическая: отставание от даты завершения на { $days } рабочий день
            [few] Критическая: отставание от даты завершения на { $days } рабочих дня
            [many] Критическая: отставание от даты завершения на { $days } рабочих дней
           *[other] Критическая: отставание от даты завершения на { $days } рабочего дня
        }
       *[other] Критическая: без резерва
    }
gantt-tip-slack =
    { $days ->
        [1] Резерв: один рабочий день
        [one] Резерв: { $days } рабочий день
        [few] Резерв: { $days } рабочих дня
        [many] Резерв: { $days } рабочих дней
       *[other] Резерв: { $days } рабочего дня
    }
gantt-tip-baseline = Базовый план: { $dates }
gantt-tip-slip =
    { $sign ->
        [late] { $days ->
            [1] На один день позже
            [one] На { $days } день позже
            [few] На { $days } дня позже
            [many] На { $days } дней позже
           *[other] На { $days } дня позже
        }
        [early] { $days ->
            [1] На один день раньше
            [one] На { $days } день раньше
            [few] На { $days } дня раньше
            [many] На { $days } дней раньше
           *[other] На { $days } дня раньше
        }
       *[other] По датам базового плана
    }
gantt-tip-new = Новая после базового плана
