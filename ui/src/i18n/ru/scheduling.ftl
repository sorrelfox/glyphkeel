# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Working-day calendars and automatic scheduling

project-settings-schedule = Расписание
workdays-scheduling = Планирование
workdays-auto = Планировать автоматически
workdays-auto-about = Когда меняются даты или оценка задачи, задачи, которые её ждут, сдвигаются позже по рабочим дням в том же изменении. Задачи, запланированные вручную, остаются на месте.
workdays-auto-on = Теперь проект планируется автоматически
workdays-auto-off = Проект больше не планируется автоматически
workdays-week = Рабочая неделя
workdays-own = Свои рабочие дни
workdays-own-about = Выключено: проект следует рабочим дням рабочего пространства.
workdays-days = Рабочие дни
workdays-days-about = Критический путь и автоматическое планирование учитывают только эти дни.
workdays-changed = Рабочие дни изменены
workdays-holidays = Праздники
workdays-holidays-none = Праздников пока нет
workdays-holiday-project = { $name } ({ $project })
workdays-holiday-remove = Удалить праздник { $day }
workdays-holiday-add = Добавить праздник
workdays-holiday-day = День
workdays-holiday-name = Название
workdays-holiday-add-button = Добавить
workdays-holiday-added = { $day } теперь праздник
workdays-holiday-removed = { $day } больше не праздник
workdays-import = Импорт праздников
workdays-import-about = Из файла календаря (.ics) на этом компьютере; ничего не загружается.
workdays-import-path = Имя файла в папке экспорта
workdays-import-choose = Выбрать файл…
workdays-import-found =
    { $count ->
        [one] { $file }: { $count } новый праздник
        [few] { $file }: { $count } новых праздника
       *[other] { $file }: { $count } новых праздников
    }{ $skipped ->
        [0] {""}
        [one] , { $skipped } день уже праздник
        [few] , { $skipped } дня уже праздники
       *[other] , { $skipped } дней уже праздники
    }
workdays-import-run =
    { $count ->
        [one] Импортировать { $count } праздник
        [few] Импортировать { $count } праздника
       *[other] Импортировать { $count } праздников
    }
workdays-imported =
    { $count ->
        [one] Импортирован { $count } праздник
        [few] Импортировано { $count } праздника
       *[other] Импортировано { $count } праздников
    }

## The Gantt chart: scheduling

gantt-schedule-automatically = Планировать автоматически
gantt-tip-working-days =
    { $count ->
        [one] { $count } рабочий день
        [few] { $count } рабочих дня
       *[other] { $count } рабочих дней
    }
gantt-tip-pinned = Запланирована вручную
prop-pinned = Запланирована вручную
schedule-reschedule-button = Перепланировать всё…
schedule-reschedule-title = Перепланировать всё
schedule-reschedule-about = Каждая задача начнётся в рабочий день после окончания блокирующих задач плюс задержка и сохранит свою длительность в рабочих днях. Закрытые задачи и задачи, запланированные вручную, остаются на месте.
schedule-reschedule-earlier = Также сдвигать задачи раньше
schedule-reschedule-reading = Подсчёт сдвигов…
schedule-reschedule-summary =
    { $count ->
        [0] Ничего сдвигать не нужно.
        [one] Сдвинется { $count } задача:
        [few] Сдвинутся { $count } задачи:
       *[other] Сдвинутся { $count } задач:
    }
schedule-reschedule-list = Задачи, которые сдвинутся
schedule-moved-later =
    { $days ->
        [one] на { $days } день позже, на { $from } – { $to }
        [few] на { $days } дня позже, на { $from } – { $to }
       *[other] на { $days } дней позже, на { $from } – { $to }
    }
schedule-moved-earlier =
    { $days ->
        [one] на { $days } день раньше, на { $from } – { $to }
        [few] на { $days } дня раньше, на { $from } – { $to }
       *[other] на { $days } дней раньше, на { $from } – { $to }
    }
schedule-reschedule-run =
    { $count ->
        [0] Сдвинуть
        [one] Сдвинуть { $count } задачу
        [few] Сдвинуть { $count } задачи
       *[other] Сдвинуть { $count } задач
    }
schedule-rescheduled =
    { $count ->
        [one] Сдвинута { $count } задача
        [few] Сдвинуты { $count } задачи
       *[other] Сдвинуто { $count } задач
    }
history-moved-by-scheduling = Сдвинуто планированием
history-field-pinned = Запланирована вручную
history-field-schedule_automatically = Планировать автоматически
history-field-work_days = Рабочие дни

## The Gantt chart: groups by project, and PDF

gantt-group-project =
    { $count ->
        [one] { $name } ({ $key }): { $count } задача
        [few] { $name } ({ $key }): { $count } задачи
       *[other] { $name } ({ $key }): { $count } задач
    }
gantt-project-fold = Свернуть { $project }
gantt-project-unfold = Развернуть { $project }
gantt-export-pdf = Файл PDF…
gantt-export-file-pdf = { $project } диаграмма Ганта { $date }.pdf
gantt-pdf-title = Сохранить как PDF
gantt-pdf-save = Сохранить
gantt-pdf-paper = Бумага
gantt-pdf-paper-a4 = A4
gantt-pdf-paper-letter = Letter
gantt-pdf-layout = Раскладка
gantt-pdf-layout-pages = Страницы по времени
gantt-pdf-layout-fit = На одну страницу
gantt-pdf-pages =
    { $count ->
        [one] { $count } страница, альбомная
        [few] { $count } страницы, альбомные
       *[other] { $count } страниц, альбомные
    }
gantt-pdf-about = Диаграмма печатается в светлой теме, таблица задач повторяется на каждой странице.
gantt-pdf-page-title = { $title } · страница { $page } из { $count }

## The timeline of several projects

timeline-title = Временная шкала
timeline-toolbar = Временная шкала
timeline-status =
    { $projects ->
        [one] { $projects } проект
        [few] { $projects } проекта
       *[other] { $projects } проектов
    }, { $tasks ->
        [one] { $tasks } задача с датами
        [few] { $tasks } задачи с датами
       *[other] { $tasks } задач с датами
    }
timeline-status-none = Проекты не выбраны
timeline-moved = { $key } сдвинута
timeline-export-file = Временная шкала { $date }.png
timeline-export-file-pdf = Временная шкала { $date }.pdf
timeline-view-none = Выбранные проекты
timeline-pick = Проекты
timeline-pick-label = Проекты: { $picked }
timeline-pick-nothing = нет
timeline-pick-folders = Проекты папки
timeline-pick-projects = Проекты
timeline-choose = Выберите проекты или папку, чтобы увидеть их на одной временной шкале.
folder-timeline = Временная шкала
my-work-timeline = Временная шкала
