# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## The flow reports: tasks created against closed, the cumulative flow and
## cycle time, read from the history.

view-reports = Отчёты
action-reports = Отчёты

flow-tabs = Отчёт
flow-tab-created-closed = Создано и закрыто
flow-tab-cumulative = Накопленный поток
flow-tab-cycle = Время цикла

## The controls

flow-bucket = Длина периода
flow-bucket-day = Дни
flow-bucket-week = Недели
flow-bucket-month = Месяцы
flow-last-30-days = Последние 30 дней
flow-last-12-weeks = Последние 12 недель
flow-last-12-months = Последние 12 месяцев
flow-type = Тип
flow-any-type = Любой тип
flow-label = Метка
flow-any-label = Любая метка
flow-version = Версия
flow-any-version = Любая версия
flow-query = Запрос
flow-query-placeholder = Уточните запросом и нажмите Enter
flow-actor = Кем
flow-actor-anyone = Кем угодно
flow-actor-people = Людьми
flow-actor-agents = Агентами
flow-group-by = Полосы
flow-by-status = По статусу
flow-by-category = По категории
flow-metric = Показывать время
flow-as-table = Показать таблицей
flow-export = Экспорт в CSV
flow-exported = Отчёт экспортирован
# Names of saved files, without their extension; { $from } and { $to } are days such as 2026-11-01.
flow-file-created-closed = создано-закрыто-{ $from }-{ $to }
flow-file-cumulative = накопительная-диаграмма-{ $from }-{ $to }
flow-file-cycle = время-цикла-{ $from }-{ $to }

## Categories of statuses, as bands of the cumulative flow

flow-category-todo = К выполнению
flow-category-in-progress = В работе
flow-category-done = Готово
flow-category-cancelled = Отменено

## Series, columns and figures

flow-period = Период
flow-created = Создано
flow-closed = Закрыто
flow-reopened = Открыто заново
flow-open = Открыто в конце
flow-total = Всего
flow-cycle-time = Время цикла
flow-lead-time = Время выполнения
flow-cycle-help = От первого перехода в работу до последнего закрытия.
flow-lead-help = От создания до последнего закрытия.
flow-stat-count = Задачи
flow-stat-mean = Среднее
flow-stat-median = Медиана
flow-stat-p85 = 85-й процентиль
flow-stat-p95 = 95-й процентиль
flow-stat-min = Минимум
flow-stat-max = Максимум
flow-task = Задача
flow-closed-on = Закрыта
flow-not-started = Не была в работе
flow-no-value = –
flow-tasks-shown = { $total ->
    [1] Единственная задача, закрытая за эти дни.
    [one] Последние { $shown } из { $total } задачи, закрытой за эти дни; в экспорте есть все.
   *[other] Последние { $shown } из { $total } задач, закрытых за эти дни; в экспорте есть все.
}
flow-none = За эти дни задач нет.
flow-none-closed = За эти дни ни одна задача не закрыта.
flow-before = { $count ->
    [1] Одна задача была открыта до первого дня.
    [one] { $count } задача была открыта до первого дня.
    [few] { $count } задачи были открыты до первого дня.
    [many] { $count } задач были открыты до первого дня.
   *[other] { $count } задачи были открыты до первого дня.
}

## The charts and what they say to screen readers

flow-chart-created-closed = Созданные и закрытые задачи с { $from } по { $to }
flow-chart-cumulative = Задачи в каждом статусе на конец каждого периода, с { $from } по { $to }
flow-chart-cycle = Время до закрытия каждой задачи, с { $from } по { $to }
flow-chart-keys = Стрелками влево и вправо читайте периоды по одному; Home и End переходят к первому и последнему.
flow-summary-created-closed = { $created ->
    [1] Создана одна задача
    [one] Создана { $created } задача
    [few] Создано { $created } задачи
    [many] Создано { $created } задач
   *[other] Создано { $created } задачи
}, { $closed ->
    [1] одно закрытие
    [one] { $closed } закрытие
    [few] { $closed } закрытия
    [many] { $closed } закрытий
   *[other] { $closed } закрытия
}, { $open ->
    [1] одна задача открыта в конце.
    [one] { $open } задача открыта в конце.
    [few] { $open } задачи открыты в конце.
    [many] { $open } задач открыто в конце.
   *[other] { $open } задачи открыто в конце.
}
flow-summary-cumulative = { $count ->
    [1] Одна задача на конец последнего периода.
    [one] { $count } задача на конец последнего периода.
    [few] { $count } задачи на конец последнего периода.
    [many] { $count } задач на конец последнего периода.
   *[other] { $count } задачи на конец последнего периода.
}
flow-summary-cycle = { $count ->
    [0] Закрытых задач нет.
    [1] Закрыта одна задача; медиана времени цикла { $median }.
    [one] Закрыта { $count } задача; медиана времени цикла { $median }.
    [few] Закрыто { $count } задачи; медиана времени цикла { $median }.
    [many] Закрыто { $count } задач; медиана времени цикла { $median }.
   *[other] Закрыто { $count } задачи; медиана времени цикла { $median }.
}
flow-point-created-closed = { $period }: создано { $created }, закрыто { $closed }, открыто заново { $reopened }, открыто { $open }
flow-point-cumulative = { $period }: { $count ->
    [1] одна задача
    [one] { $count } задача
    [few] { $count } задачи
    [many] { $count } задач
   *[other] { $count } задачи
}
flow-point-band = { $name }: { $count }
flow-point-cycle = { $period }: { $count ->
    [0] закрытых задач нет
    [1] закрыта одна задача, время цикла { $cycle }, время выполнения { $lead }
    [one] закрыта { $count } задача, медиана времени цикла { $cycle }, медиана времени выполнения { $lead }
    [few] закрыто { $count } задачи, медиана времени цикла { $cycle }, медиана времени выполнения { $lead }
    [many] закрыто { $count } задач, медиана времени цикла { $cycle }, медиана времени выполнения { $lead }
   *[other] закрыто { $count } задачи, медиана времени цикла { $cycle }, медиана времени выполнения { $lead }
}
flow-line-median = Медиана
flow-line-p85 = 85-й процентиль

## The planning reports: sprint velocity, burn-up and estimate accuracy

plan-tab-velocity = Скорость
plan-tab-burnup = Диаграмма выполнения
plan-tab-estimates = Точность оценок
plan-measure = Мера
plan-measure-tasks = Задачи
plan-measure-estimate = Оценка в часах
plan-measure-field = Числовое поле
plan-field = Поле
plan-target = Версия или спринт
# $name is a version's name.
plan-target-version = Версия { $name }
# $name is a sprint's name.
plan-target-sprint = Спринт { $name }
# Days counted back from today, a quick choice of range.
plan-last-days = { $days ->
    [one] Последний { $days } день
    [few] Последние { $days } дня
    [many] Последние { $days } дней
   *[other] Последние { $days } дня
}
# Names of saved files, without their extension.
plan-file-velocity = скорость-{ $project }
plan-file-burnup = диаграмма-выполнения-{ $name }
plan-file-estimates = оценки-{ $from }-{ $to }

plan-sprint = Спринт
plan-committed = Взято
plan-completed = Выполнено
plan-average = Среднее за 3 последних
plan-tasks-done = Выполнено задач
# $done of $total tasks, such as "4 of 6".
plan-of = { $done } из { $total }
plan-scope = Объём
plan-forecast-line = Прогноз
# $date is a formatted day.
plan-forecast = В этом темпе: { $date }
plan-velocity-none = Завершённых спринтов пока нет.
plan-burnup-nothing = В этом проекте нет версий и начатых спринтов.
plan-burnup-empty = Пока нечего показать.
# $sprint is the next sprint's name; $planned and $average are amounts of work, formatted.
plan-hint = Запланировано на { $sprint }: { $planned } · средняя скорость: { $average }

plan-chart-velocity = Взятая и выполненная работа по спринтам проекта { $project }
plan-chart-burnup = Объём и выполненная работа: { $name }, по дням
plan-chart-estimates = Закрытые задачи по затраченному времени относительно оценки, с { $from } по { $to }
plan-summary-velocity = Средняя скорость { $average } за { $count ->
    [1] последний спринт.
    [one] последний { $count } спринт.
    [few] последние { $count } спринта.
    [many] последние { $count } спринтов.
   *[other] последние { $count } спринта.
}
plan-summary-burnup = Выполнено { $completed } из { $scope }.
plan-summary-burnup-forecast = Выполнено { $completed } из { $scope }; в этом темпе готово { $date }.
plan-summary-estimates = { $count ->
    [1] Сравнена одна задача
    [one] Сравнена { $count } задача
    [few] Сравнено { $count } задачи
    [many] Сравнено { $count } задач
   *[other] Сравнено { $count } задачи
}: медианное отношение { $median }, в пределах 20%: { $within }.
plan-point-velocity = { $sprint }: взято { $committed }, выполнено { $completed }, в среднем { $average }
plan-point-burnup = { $date }: выполнено { $completed } из { $scope }
plan-point-burnup-ahead = { $date }: ещё впереди
plan-point-bin = { $range }: { $count ->
    [1] одна задача
    [one] { $count } задача
    [few] { $count } задачи
    [many] { $count } задач
   *[other] { $count } задачи
}

## Estimate accuracy

# A ratio of time spent to time estimated, such as 1.4×.
plan-ratio = { $ratio }×
plan-ratio-column = Затрачено ÷ оценка
plan-ratio-range = Затраченное время относительно оценки
plan-bin-1 = Половина или меньше
plan-bin-2 = Меньше более чем на 20%
plan-bin-3 = В пределах 20%
plan-bin-4 = Больше на 20–50%
plan-bin-5 = Больше на 50–100%
plan-bin-6 = Более чем вдвое
plan-on-target = В пределах 20%
plan-off-target = Дальше
plan-stat-tasks = Задачи
plan-stat-median = Медианное отношение
plan-stat-within = В пределах 20%
plan-stat-over = Больше
plan-stat-under = Меньше
plan-stat-estimated = Оценено
plan-stat-spent = Затрачено
plan-outliers = Самые далёкие
plan-type = Тип
plan-estimates-none = За эти дни нет закрытых задач с оценкой и учтённым временем.
plan-excluded = Не учтены: { $estimate ->
    [1] одна задача без оценки
    [one] { $estimate } задача без оценки
    [few] { $estimate } задачи без оценки
    [many] { $estimate } задач без оценки
   *[other] { $estimate } задачи без оценки
}, { $time ->
    [1] одна без учтённого времени.
    [one] { $time } без учтённого времени.
    [few] { $time } без учтённого времени.
    [many] { $time } без учтённого времени.
   *[other] { $time } без учтённого времени.
}
# The grouping, and the column of the groups' names.
plan-group-none = Без группировки
plan-group-type = Тип
plan-group-label = Метка
plan-group-project = Проект
plan-group-work_kind = Тип работы
plan-group-month = Месяц закрытия
# The group of tasks that have no value.
plan-group-none-none = Все задачи
plan-group-none-type = Без типа
plan-group-none-label = Без метки
plan-group-none-project = Без проекта
plan-group-none-work_kind = Без типа работы
plan-group-none-month = Без месяца
# $by is the grouping, such as "Type".
plan-groups = Точность оценок, группировка: { $by }
plan-tab-workload = Загрузка
load-weeks = Недели
load-weeks-count = { $count ->
    [one] { $count } неделя
    [few] { $count } недели
    [many] { $count } недель
   *[other] { $count } недели
}
load-group-none = Без группировки
load-group-project = По проектам
load-group-label = По меткам
# The group of tasks without a label, and a group without a name.
load-no-label = Без метки
load-no-group = Прочее
# Name of a saved file, without its extension.
load-file = загрузка-{ $from }-{ $to }
load-planned = Запланировано
load-capacity = Ёмкость
load-over-part = Сверх ёмкости
load-over-weeks = Недели сверх ёмкости
load-unscheduled = Без дат
load-overdue = Просрочено
# $hours is the hours per working day, $days the working days per week, from the workspace settings.
load-basis = Ёмкость: { $hours ->
    [one] { $hours } час
    [few] { $hours } часа
    [many] { $hours } часов
   *[other] { $hours } часа
} в день, { $days ->
    [one] { $days } рабочий день
    [few] { $days } рабочих дня
    [many] { $days } рабочих дней
   *[other] { $days } рабочего дня
} в неделю, начиная с сегодня.
load-week = Неделя
load-working-days = Рабочие дни
load-state = Загрузка
load-tasks = Задачи
load-show-tasks = { $count ->
    [0] Нет задач
    [one] Показать { $count } задачу
    [few] Показать { $count } задачи
    [many] Показать { $count } задач
   *[other] Показать { $count } задачи
}
load-over = Перегрузка: { $hours }
load-fits = Свободно: { $hours }
load-no-capacity = Рабочего времени не осталось
# A week's label under the chart when it is over capacity; $week is its first day.
load-axis-over = { $week } (перегрузка)
load-chart = Запланированная работа и ёмкость по неделям, с { $from } по { $to }
load-summary = Запланировано { $planned } при ёмкости { $capacity } за { $weeks ->
    [one] { $weeks } неделю
    [few] { $weeks } недели
    [many] { $weeks } недель
   *[other] { $weeks } недели
}; ни одна неделя не перегружена.
# $list names the weeks over capacity by their first days.
load-summary-over = Запланировано { $planned } при ёмкости { $capacity } за { $weeks ->
    [one] { $weeks } неделю
    [few] { $weeks } недели
    [many] { $weeks } недель
   *[other] { $weeks } недели
}; сверх ёмкости { $over ->
    [one] { $over } неделя
    [few] { $over } недели
    [many] { $over } недель
   *[other] { $over } недели
}: { $list }.
# $state is load-over, load-fits or load-no-capacity.
load-point = { $week }: запланировано { $planned } из { $capacity }, { $state }, { $count ->
    [0] нет задач
    [one] { $count } задача
    [few] { $count } задачи
    [many] { $count } задач
   *[other] { $count } задачи
}
load-point-parts = { $point }: { $parts }
load-point-part = { $name } { $hours }
load-without-estimate = { $count ->
    [one] { $count } задача с датами не имеет оценки и не учитывается.
    [few] { $count } задачи с датами не имеют оценки и не учитываются.
    [many] { $count } задач с датами не имеют оценки и не учитываются.
   *[other] { $count } задачи с датами не имеют оценки и не учитываются.
}
load-choose-week = Выберите неделю
load-week-option = { $week } ({ $planned })
load-week-tasks = Задачи недели { $week }
load-week-figures = Запланировано { $planned } из { $capacity }: { $state }
load-outside = Вне этих недель
load-unscheduled-count = { $count ->
    [one] Без дат: { $count } задача
    [few] Без дат: { $count } задачи
    [many] Без дат: { $count } задач
   *[other] Без дат: { $count } задачи
}
load-overdue-count = { $count ->
    [one] Просрочено: { $count } задача
    [few] Просрочено: { $count } задачи
    [many] Просрочено: { $count } задач
   *[other] Просрочено: { $count } задачи
}
load-no-tasks = Нет задач.
load-in-week = Эта неделя
load-remaining = Осталось
load-start = Начало
load-due = Срок
load-no-date = Нет
load-more-tasks = Показано задач: { $shown } из { $count }.
# $date is the date now, or "None".
load-move-start = Перенести дату начала { $key }, сейчас { $date }
load-move-due = Перенести срок { $key }, сейчас { $date }
load-move-start-title = Дата начала { $key }
load-move-due-title = Срок { $key }
load-of = { $planned } из { $capacity }
load-meter = { $week }: запланировано { $planned } из { $capacity }, { $state }
load-strip = Загрузка по неделям
load-strip-week = Запланировано { $planned } из { $capacity }: { $state }
load-strip-over = Перегрузка: { $planned } из { $capacity }
load-gantt-switch = Загрузка

## The hint in the task panel's estimate field, when switched on in the preferences.
## $type is a task type's name, $ratio a formatted ratio (such as 1.4×), $count the closed tasks it comes from.

estimate-hint-over = Ваши оценки для типа «{ $type }» обычно занижены: уходит { $ratio } от оценки (закрытых задач: { $count }).
estimate-hint-under = Задачи типа «{ $type }» обычно занимают { $ratio } от оценки (закрытых задач: { $count }).
