# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Importing the exports of other tools: Trello, Todoist, GitHub issues and
# Markdown notes; and the imported history in the activity log.

action-import-tool = Импорт из другой программы…
project-import-tool = Импорт из другой программы…
data-import-tool-about = Перенесите доску Trello, резервную копию Todoist, задачи GitHub или чек-листы Markdown из экспортированного файла. Из самих этих сервисов ничего не читается.

tools-title = Импорт из другой программы
tools-title-into = Импорт из другой программы в { $project }
tools-kind = Откуда экспорт
tools-kind-trello = Доска Trello (JSON)
tools-kind-todoist = Резервная копия Todoist (ZIP или CSV)
tools-kind-github = Задачи GitHub (JSON)
tools-kind-markdown = Заметки Markdown
tools-about-trello = В Trello откройте меню доски, затем Print, export and share, затем Export as JSON и выберите файл здесь. Списки становятся статусами, карточки — задачами, вложения — ссылками.
tools-about-todoist = В Todoist откройте Settings, затем Backups и скачайте резервную копию или экспортируйте один проект в CSV-файл. Каждый проект резервной копии становится проектом здесь.
tools-about-github = Выполните в репозитории gh issue list --state all --limit 10000 --json number,title,body,state,labels,milestone,createdAt,closedAt,comments,assignees,url > issues.json и выберите файл здесь. Повторный импорт позже обновит задачи.
tools-about-markdown = Пункты чек-листов становятся задачами; в заметке без флажков — каждый пункт списка. Вложенность даёт подзадачи, #теги — метки; сроки и приоритеты читаются в том виде, в каком их пишет плагин Tasks для Obsidian.
tools-new-project = Новый проект
tools-new-key = Ключ нового проекта
tools-new-key-auto = Ключ (из названия)
tools-choose-file = Выбрать файл…
tools-file-name = Файл в папке экспорта
tools-choose-folder = Выбрать папку…
tools-paste = Или вставьте заметку
tools-paste-placeholder = - [ ] Забронировать зал #событие
tools-pasted = Вставленная заметка
tools-other-file = Начать заново
tools-keep-dates = Сохранить даты и историю из другой программы
tools-archived = Импортировать архивные карточки как закрытые задачи
tools-card-people = Сохранить участников карточек в поле «Trello people»
tools-sections-as = Разделы станут
tools-headings-as = Заголовки станут
tools-as-statuses = Статусами
tools-as-labels = Метками
tools-as-nothing = Ничем
tools-pull-requests = Также импортировать pull requests
tools-priorities = Запись приоритетов
tools-priorities-none = Только отметки Obsidian
tools-priorities-bangs = !!! срочный, !! высокий, ! обычный
tools-priorities-letters = От (A) до (D), как в todo.txt
tools-write-back = Записать новые ключи в файл, сохранив его копию
tools-summary = Что создаст импорт
tools-summary-items = { $count ->
        [1] Один элемент в файле
        [one] { $count } элемент в файле
        [few] { $count } элемента в файле
        [many] { $count } элементов в файле
       *[other] { $count } элемента в файле
    }
tools-summary-created = { $count ->
        [0] Нет новых задач
        [1] Одна новая задача
        [one] { $count } новая задача
        [few] { $count } новые задачи
        [many] { $count } новых задач
       *[other] { $count } новой задачи
    }
tools-summary-updated = { $count ->
        [1] Одна задача обновлена
        [one] { $count } задача обновлена
        [few] { $count } задачи обновлены
        [many] { $count } задач обновлено
       *[other] { $count } задачи обновлено
    }
tools-summary-unchanged = { $count ->
        [1] Одна задача уже актуальна
        [one] { $count } задача уже актуальна
        [few] { $count } задачи уже актуальны
        [many] { $count } задач уже актуальны
       *[other] { $count } задачи уже актуальны
    }
tools-summary-skipped = { $count ->
        [0] Ничего не пропущено
        [1] Один элемент пропущен
        [one] { $count } элемент пропущен
        [few] { $count } элемента пропущено
        [many] { $count } элементов пропущено
       *[other] { $count } элемента пропущено
    }
tools-summary-subtasks = { $count ->
        [0] Нет подзадач
        [1] Одна подзадача
        [one] { $count } подзадача
        [few] { $count } подзадачи
        [many] { $count } подзадач
       *[other] { $count } подзадачи
    }
tools-summary-comments = { $count ->
        [0] Нет комментариев
        [1] Один комментарий
        [one] { $count } комментарий
        [few] { $count } комментария
        [many] { $count } комментариев
       *[other] { $count } комментария
    }
tools-summary-dated = { $count ->
        [1] Одна задача сохраняет свои даты
        [one] { $count } задача сохраняет свои даты
        [few] { $count } задачи сохраняют свои даты
        [many] { $count } задач сохраняют свои даты
       *[other] { $count } задачи сохраняют свои даты
    }
tools-summary-recurring = { $count ->
        [1] Одна повторяющаяся задача
        [one] { $count } повторяющаяся задача
        [few] { $count } повторяющиеся задачи
        [many] { $count } повторяющихся задач
       *[other] { $count } повторяющейся задачи
    }
tools-summary-new-project = Новый проект { $key }
tools-statuses = Статусы
tools-source-status-trello = Список
tools-source-status-todoist = Раздел
tools-source-status-github = Состояние
tools-source-status-markdown = Заголовок
tools-status-here = Статус здесь
tools-status-here-of = Статус для { $name }
tools-status-new = Новый
tools-status-category = Категория
tools-status-category-of = Категория для { $name }
tools-status-items = Элементы
tools-category-todo = К выполнению
tools-category-in_progress = В работе
tools-category-done = Готово
tools-category-cancelled = Отменено
tools-file-problems = Проблемы файла
tools-tree = Элементы
tools-tree-empty = В файле нет элементов.
tools-tree-more = { $count ->
        [1] Ещё один элемент
        [one] Ещё { $count } элемент
        [few] Ещё { $count } элемента
        [many] Ещё { $count } элементов
       *[other] Ещё { $count } элемента
    }
tools-item-level = Подзадача, уровень { $level }:
tools-item-due = Срок: { $date }
tools-item-checklist = Чек-лист: { $done } из { $total }
tools-outcome-updated = Обновлена
tools-outcome-unchanged = Актуальна
tools-outcome-skipped = Пропущена
tools-import-start = { $count ->
        [0] Импортировать
        [1] Импортировать одну задачу
        [one] Импортировать { $count } задачу
        [few] Импортировать { $count } задачи
        [many] Импортировать { $count } задач
       *[other] Импортировать { $count } задачи
    }
tools-imported = { $count ->
        [1] Одна задача импортирована в { $projects }.
        [one] { $count } задача импортирована в { $projects }.
        [few] { $count } задачи импортированы в { $projects }.
        [many] { $count } задач импортировано в { $projects }.
       *[other] { $count } задачи импортировано в { $projects }.
    }

activity-show-imported = Показать импортированную историю
activity-imported-from = Импортировано из { $source ->
        [archive] архива
        [csv] CSV-файла
        [trello] Trello
        [todoist] Todoist
        [github] GitHub
        [markdown] Markdown
       *[other] { $source }
    }
