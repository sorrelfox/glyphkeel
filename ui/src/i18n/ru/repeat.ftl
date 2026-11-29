# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Recurring tasks and templates.

## A rule in words. $interval is a number; $days a list of weekday names;
## $weekday a weekday's name, $month a month's name, $date a month and day.

repeat-daily = { $interval ->
        [1] Каждый день
        [one] Каждые { $interval } день
        [few] Каждые { $interval } дня
        [many] Каждые { $interval } дней
       *[other] Каждые { $interval } дня
    }
repeat-weekly = { $interval ->
        [1] Каждую неделю: { $days }
        [one] Каждые { $interval } неделю: { $days }
        [few] Каждые { $interval } недели: { $days }
        [many] Каждые { $interval } недель: { $days }
       *[other] Каждые { $interval } недели: { $days }
    }
repeat-monthly-day = { $interval ->
        [1] Каждый месяц, { $day }-го числа
        [one] Каждые { $interval } месяц, { $day }-го числа
        [few] Каждые { $interval } месяца, { $day }-го числа
        [many] Каждые { $interval } месяцев, { $day }-го числа
       *[other] Каждые { $interval } месяца, { $day }-го числа
    }
repeat-monthly-last-day = { $interval ->
        [1] Каждый месяц, в последний день
        [one] Каждые { $interval } месяц, в последний день
        [few] Каждые { $interval } месяца, в последний день
        [many] Каждые { $interval } месяцев, в последний день
       *[other] Каждые { $interval } месяца, в последний день
    }
repeat-monthly-weekday = { $interval ->
        [1] Каждый месяц: { $weekday }
        [one] Каждые { $interval } месяц: { $weekday }
        [few] Каждые { $interval } месяца: { $weekday }
        [many] Каждые { $interval } месяцев: { $weekday }
       *[other] Каждые { $interval } месяца: { $weekday }
    }
repeat-yearly-day = { $interval ->
        [1] Каждый год, { $date }
        [one] Каждые { $interval } год, { $date }
        [few] Каждые { $interval } года, { $date }
        [many] Каждые { $interval } лет, { $date }
       *[other] Каждые { $interval } года, { $date }
    }
repeat-yearly-last-day = { $interval ->
        [1] Каждый год, { $month }: последний день
        [one] Каждые { $interval } год, { $month }: последний день
        [few] Каждые { $interval } года, { $month }: последний день
        [many] Каждые { $interval } лет, { $month }: последний день
       *[other] Каждые { $interval } года, { $month }: последний день
    }
repeat-yearly-weekday = { $interval ->
        [1] Каждый год, { $month }: { $weekday }
        [one] Каждые { $interval } год, { $month }: { $weekday }
        [few] Каждые { $interval } года, { $month }: { $weekday }
        [many] Каждые { $interval } лет, { $month }: { $weekday }
       *[other] Каждые { $interval } года, { $month }: { $weekday }
    }
# $nth is 1 to 5, or -1 for the last.
repeat-nth-weekday = { $nth ->
        [1] { $weekday } с 1-го по 7-е число
        [2] { $weekday } с 8-го по 14-е число
        [3] { $weekday } с 15-го по 21-е число
        [4] { $weekday } с 22-го по 28-е число
        [5] { $weekday } с 29-го числа
       *[other] { $weekday } в последние 7 дней месяца
    }
repeat-after-done-days = { $interval ->
        [one] Через { $interval } день после выполнения
        [few] Через { $interval } дня после выполнения
        [many] Через { $interval } дней после выполнения
       *[other] Через { $interval } дня после выполнения
    }
repeat-after-done-weeks = { $interval ->
        [one] Через { $interval } неделю после выполнения
        [few] Через { $interval } недели после выполнения
        [many] Через { $interval } недель после выполнения
       *[other] Через { $interval } недели после выполнения
    }
repeat-after-done-months = { $interval ->
        [one] Через { $interval } месяц после выполнения
        [few] Через { $interval } месяца после выполнения
        [many] Через { $interval } месяцев после выполнения
       *[other] Через { $interval } месяца после выполнения
    }
repeat-after-done-years = { $interval ->
        [one] Через { $interval } год после выполнения
        [few] Через { $interval } года после выполнения
        [many] Через { $interval } лет после выполнения
       *[other] Через { $interval } года после выполнения
    }
repeat-with-until = { $rule }, до { $until }
repeat-with-count = { $count ->
        [1] { $rule }, один раз
        [one] { $rule }, { $count } раз
        [few] { $rule }, { $count } раза
        [many] { $rule }, { $count } раз
       *[other] { $rule }, { $count } раза
    }

## The task panel.

prop-repeats = Повторение
repeat-none = Не повторяется
repeat-value = Повторение: { $value }
repeat-title = Повторять задачу
repeat-every = Раз в
repeat-interval = Сколько
repeat-unit = Единица
repeat-unit-option = { $unit ->
        [day] { $count ->
            [one] день
            [few] дня
            [many] дней
           *[other] дня
        }
        [week] { $count ->
            [one] неделю
            [few] недели
            [many] недель
           *[other] недели
        }
        [month] { $count ->
            [one] месяц
            [few] месяца
            [many] месяцев
           *[other] месяца
        }
       *[year] { $count ->
            [one] год
            [few] года
            [many] лет
           *[other] года
        }
    }
repeat-weekdays = По дням
repeat-monthly-by = Когда
repeat-by-day = В число месяца
repeat-by-last-day = В последний день
repeat-by-weekday = В день недели
repeat-day-of-month = Число месяца
repeat-week-of-month = Неделя месяца
repeat-nth-option = { $nth ->
        [1] Первая
        [2] Вторая
        [3] Третья
        [4] Четвёртая
        [5] Пятая
       *[other] Последняя
    }
repeat-weekday = День недели
repeat-month = Месяц
repeat-ends = Окончание
repeat-ends-never = Никогда
repeat-ends-on = В дату
repeat-ends-after = После числа повторений
repeat-until = Дата окончания
repeat-count = Число повторений
repeat-count-suffix = { $count ->
        [one] раз
        [few] раза
        [many] раз
       *[other] раза
    }
repeat-from = Следующая дата считается от
repeat-from-schedule = Расписания
repeat-from-completion = Выполнения
repeat-create = Создавать следующую
repeat-create-on-close = При закрытии этой
repeat-create-ahead = Заранее, к её дате
repeat-days-ahead = Дней заранее
repeat-days-ahead-suffix = { $count ->
        [one] день до её даты
        [few] дня до её даты
        [many] дней до её даты
       *[other] дня до её даты
    }
repeat-text = Или введите правило
repeat-text-placeholder = напр., every 2 weeks on mon and thu
repeat-text-hint = Введённые слова важнее выбора выше.
repeat-preview = Следующие даты
repeat-preview-none = У правила нет дат.
repeat-save = Сохранить
repeat-stop = Не повторять
repeat-skip = Пропустить эту
repeat-update-details = Брать данные этой задачи для следующих
repeat-note = Изменения этой задачи касаются только этого повторения. Следующие создаются по данным серии, если только вы не возьмёте для них данные этой задачи.
repeat-next = Следующая: { $date }
repeat-next-after-done = Следующая дата будет назначена после выполнения этой.
repeat-next-none = После этой дат больше нет.
repeat-made = { $count ->
        [one] Пока { $count } повторение
        [few] Пока { $count } повторения
        [many] Пока { $count } повторений
       *[other] Пока { $count } повторения
    }
repeat-series-title = Новые получают название «{ $title }».
toast-repeat-set = Задача повторяется.
toast-repeat-stopped = Задача больше не повторяется.
toast-repeat-skipped = Пропущено; новый срок задачи — { $date }.
toast-repeat-details = Следующие повторения возьмут данные этой задачи.

# A recurring task's marker in lists, on Today and on the calendar.
recurring-mark = Повторяющаяся задача
# A row's or a bar's accessible name with its marker; $label is the name without it.
recurring-label = { $label }, повторяется

## Templates.

template-picker = Шаблон
template-none = Без шаблона
panel-save-template = Сохранить как шаблон…
template-save-title = Сохранить как шаблон
template-name = Название
template-description = Для чего он
template-save = Сохранить шаблон
toast-template-saved = Шаблон «{ $name }» сохранён.
template-left-out = { $count ->
        [one] Пропущено, так как этого нет в проекте: { $names }
       *[other] Пропущено, так как этого нет в проекте: { $names }
    }
template-made = { $key } создана из «{ $name }».
project-template = Начать с
project-template-none = Пустой проект
project-settings-templates = Шаблоны
templates-task = Шаблоны задач проекта
templates-project = Шаблоны проектов
templates-none-task = Шаблонов задач пока нет. Сохраните задачу как шаблон из её меню.
templates-none-project = Шаблонов проектов пока нет.
# The project template that comes with Glyphkeel.
template-built-in-software = Программный проект
template-built-in-software-description = Эпики, истории, задачи и ошибки на доске: от бэклога через ревью до готовых.
template-built-in-mark = Поставляется с Glyphkeel
template-contents = Содержимое шаблона { $name }
template-show-contents = Показать содержимое
template-hide-contents = Скрыть содержимое
# The same button's accessible name: its text, then the template's name.
template-show-contents-of = Показать содержимое: { $name }
template-hide-contents-of = Скрыть содержимое: { $name }
template-contents-loading = Загрузка…
template-task-title = Название
template-task-type = Тип
template-task-priority = Приоритет
template-task-labels = Метки
template-task-estimate = Оценка
template-task-start = Начало
template-task-due = Срок
template-task-in-days = { $days ->
        [0] В день применения
        [1] Через один день после применения
        [one] Через { $days } день после применения
        [few] Через { $days } дня после применения
        [many] Через { $days } дней после применения
       *[other] Через { $days } дня после применения
    }
template-task-version = Версия
template-task-fields = Настраиваемые поля
template-task-subtasks = Подзадачи
template-setup-statuses = Статусы
template-setup-types = Типы задач
template-setup-labels = Метки
template-setup-fields = Настраиваемые поля
template-setup-field-required = { $name } (обязательное)
template-setup-agent-rules = Правила для агентов
template-setup-agent-read-only = { $count ->
        [1] Агентам нельзя менять одно поле
        [one] Агентам нельзя менять { $count } поле
        [few] Агентам нельзя менять { $count } поля
        [many] Агентам нельзя менять { $count } полей
       *[other] Агентам нельзя менять { $count } поля
    }
template-setup-wip = Лимит WIP { $limit }
template-setup-pages = Страницы вики
template-setup-tasks = Задачи
template-setup-task-templates = Шаблоны задач
template-nothing = Нет
template-rename = Название шаблона { $name }
template-describe = Описание шаблона { $name }
template-delete = Удалить { $name }
toast-template-changed = Шаблон изменён.
toast-template-deleted = Шаблон «{ $name }» удалён.
template-items-task = { $count ->
        [1] 1 задача
        [one] { $count } задача с подзадачами
        [few] { $count } задачи с подзадачами
        [many] { $count } задач с подзадачами
       *[other] { $count } задачи с подзадачами
    }
template-items-project = { $count ->
        [1] 1 задача или страница
        [one] { $count } задача или страница
        [few] { $count } задачи и страницы
        [many] { $count } задач и страниц
       *[other] { $count } задачи и страницы
    }
template-save-project = Сохранить проект как шаблон
template-include-tasks = Включить открытые задачи
template-save-project-button = Сохранить как шаблон

## Task types' default due date.

type-due-offset = Срок по умолчанию для { $name }, в днях после создания задачи
type-due-offset-suffix = { $count ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    }
type-due-offset-head = Срок через
