# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Importing tasks from a CSV file

action-import-csv = Импортировать задачи из CSV-файла…
project-import-csv = Импорт из CSV…
csv-import-about = Добавьте задачи из CSV-файла в проект, например экспорт из Jira или Redmine. То, что здесь уже есть, не меняется.
csv-title = Импорт из CSV
csv-title-into = Импорт из CSV в { $project }
csv-choose-about = Выберите CSV-файл. Его кодировка, разделитель и колонки определяются автоматически; каждый параметр можно изменить до импорта.
csv-choose = Выбрать CSV-файл…
csv-file-name = CSV-файл в папке экспорта
csv-check = Проверить
csv-checking = Чтение файла…
csv-importing = Импорт…
csv-file = Файл: { $name }
csv-project = Проект
csv-project-option = { $key } · { $name }
csv-preset = Набор настроек
csv-preset-auto = Определить по колонкам
csv-preset-detected = Определено: { $name }
csv-preset-jira = Jira
csv-preset-redmine = Redmine
csv-encoding = Кодировка
csv-encoding-auto = Определить ({ $found })
csv-separator = Разделитель
csv-separator-auto = Определить ({ $found })
csv-separator-comma = Запятая
csv-separator-semicolon = Точка с запятой
csv-separator-tab = Табуляция
csv-separator-pipe = Вертикальная черта
csv-date-order = Даты
csv-date-auto = Определить
csv-date-auto-found = Определить ({ $found })
csv-date-dmy = День, месяц, год
csv-date-mdy = Месяц, день, год
csv-date-ymd = Год, месяц, день
csv-columns = Колонки
csv-column = Колонка
csv-column-samples = Примеры
csv-column-target = Куда
csv-column-unit = Единица
csv-column-target-of = Куда идёт «{ $column }»
csv-column-unit-of = Единица для «{ $column }»
csv-target-ignore = Не импортировать
csv-target-title = Название
csv-target-description = Описание
csv-target-status = Статус
csv-target-type = Тип
csv-target-priority = Приоритет
csv-target-labels = Метки
csv-target-fix_version = Версия
csv-target-start_date = Дата начала
csv-target-due_date = Срок
csv-target-estimate = Оценка
csv-target-spent = Затраченное время
csv-target-comment = Комментарий
csv-target-key = Ключ в другой программе
csv-target-parent = Родительская задача
csv-target-blocks = Блокирует
csv-target-blocked_by = Заблокирована
csv-target-relates = Связана с
csv-target-duplicates = Дублирует
csv-target-duplicated_by = Дублируется
csv-target-clones = Клонирует
csv-target-cloned_by = Клонирована из
csv-target-relations = Связи в формате Redmine
csv-target-field = Поле: { $name }
csv-unit-seconds = Секунды
csv-unit-minutes = Минуты
csv-unit-hours = Часы
csv-unit-days = Дни
csv-unit-text = Текстом (1h 30m)
csv-create-missing = Создать недостающие статусы, типы и метки
csv-skip-invalid = Пропустить строки с ошибками
csv-summary = Что создаст импорт
csv-summary-rows = { $rows ->
        [1] Одна строка
        [one] { $rows } строка
        [few] { $rows } строки
        [many] { $rows } строк
       *[other] { $rows } строки
    }
csv-summary-created = { $count ->
        [1] Одна новая задача
        [one] { $count } новая задача
        [few] { $count } новые задачи
        [many] { $count } новых задач
       *[other] { $count } новой задачи
    }
csv-summary-skipped = { $count ->
        [0] Ни одна строка не пропущена
        [1] Одна строка пропущена
        [one] { $count } строка пропущена
        [few] { $count } строки пропущены
        [many] { $count } строк пропущено
       *[other] { $count } строки пропущено
    }
csv-summary-warnings = { $count ->
        [0] Нет строк с предупреждениями
        [1] Одна строка с предупреждениями
        [one] { $count } строка с предупреждениями
        [few] { $count } строки с предупреждениями
        [many] { $count } строк с предупреждениями
       *[other] { $count } строки с предупреждениями
    }
csv-summary-links = { $parents ->
        [1] Одна подзадача
        [one] { $parents } подзадача
        [few] { $parents } подзадачи
        [many] { $parents } подзадач
       *[other] { $parents } подзадачи
    }, { $links ->
        [1] одна связь
        [one] { $links } связь
        [few] { $links } связи
        [many] { $links } связей
       *[other] { $links } связи
    }, { $entries ->
        [1] одна запись времени
        [one] { $entries } запись времени
        [few] { $entries } записи времени
        [many] { $entries } записей времени
       *[other] { $entries } записи времени
    }, { $comments ->
        [1] один комментарий
        [one] { $comments } комментарий
        [few] { $comments } комментария
        [many] { $comments } комментариев
       *[other] { $comments } комментария
    }
csv-new-statuses = Новые статусы: { $names }
csv-new-types = Новые типы: { $names }
csv-new-labels = Новые метки: { $names }
csv-no-recurrence = Повторяющиеся задачи из файла не читаются: каждая строка становится одной задачей без повторения.
csv-blocked = Строки с ошибками останавливают импорт. Исправьте сопоставление или пропустите эти строки.
csv-problems = Строки с проблемами
csv-problems-none = Ни в одной строке нет проблем.
csv-problems-more = { $count ->
        [1] Ещё в одной строке есть проблемы.
        [one] Ещё в { $count } строке есть проблемы.
        [few] Ещё в { $count } строках есть проблемы.
        [many] Ещё в { $count } строках есть проблемы.
       *[other] Ещё в { $count } строки есть проблемы.
    }
csv-problem-line = Строка файла
csv-problem-row = Запись
csv-problem-column = Колонка
csv-problem-what = Проблема
csv-problem-error = Ошибка
csv-problem-warning = Предупреждение
csv-save-preset = Сохранить набор настроек
csv-save-preset-name = Название набора
csv-preset-saved = Набор настроек { $name } сохранён.
csv-import-start = { $count ->
        [1] Импортировать одну задачу
        [one] Импортировать { $count } задачу
        [few] Импортировать { $count } задачи
        [many] Импортировать { $count } задач
       *[other] Импортировать { $count } задачи
    }
csv-imported = { $count ->
        [1] Одна задача импортирована в { $project }.
        [one] { $count } задача импортирована в { $project }.
        [few] { $count } задачи импортированы в { $project }.
        [many] { $count } задач импортировано в { $project }.
       *[other] { $count } задачи импортировано в { $project }.
    }
