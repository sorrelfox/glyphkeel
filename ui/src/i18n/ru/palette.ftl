# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The command palette, the quick-add window and its desktop-wide shortcut.

## Command palette

palette-title = Палитра команд
palette-field = Поиск задач, проектов и действий
palette-placeholder = Поиск задач, проектов и действий
palette-results = Результаты
palette-scope = Ограничить результаты
palette-scope-all = Все
palette-scope-tasks = Задачи
palette-scope-projects = Проекты
palette-scope-actions = Действия
palette-group-recent = Недавние
palette-group-actions = Действия
palette-group-tasks = Задачи
palette-group-projects = Проекты
palette-kind-task = Задача
palette-kind-project = Проект
palette-go-to-project = Перейти: { $project }
palette-empty = Ничего не найдено.
palette-searching = Поиск…
palette-hint-move = Перемещение
palette-hint-open = Открыть
palette-hint-window = Открыть в новом окне
palette-hint-scope = Показать только
palette-hint-key = Введите ключ, например TM-41, чтобы перейти
palette-key-ctrl-enter = Ctrl Enter
palette-key-tab = Tab

## Quick add: the window the desktop-wide shortcut opens

action-quick-add = Быстрое добавление
quick-add-title = Быстрое добавление
quick-add-field = Новая задача
quick-add-placeholder = Добавьте задачу. Например: Продлить домен fri #Личное !high
quick-add-syntax = #проект выбирает проект, !high – приоритет, а дата в конце – срок.
quick-add-project = Проект
quick-add-due = Срок: { $words }
# $day is the day the engine reads in the words, for example "Fri, 27 Nov".
quick-add-due-on = Срок «{ $words }»: { $day }
quick-add-keep-date = Оставить «{ $words }» в названии
quick-add-unknown-project = Нет проекта «{ $token }»
quick-add-hint-add = Добавить
quick-add-hint-close = Закрыть
quick-add-added = { $key } добавлена
quick-add-need-title = Сначала введите название.
quick-add-no-projects = Сначала создайте проект: новые задачи попадают в него.

## Preferences: the quick-add shortcut

preferences-page-quick-add = Быстрое добавление
preferences-quick-add = Быстрое добавление
preferences-shortcut = Сочетание клавиш для быстрого добавления
preferences-shortcut-about = Открывает окно быстрого добавления из любой программы, пока Glyphkeel работает, в том числе в фоне.
preferences-shortcut-keys = Клавиши
preferences-shortcut-first-time = Рабочий стол может один раз спросить разрешение на это сочетание и, возможно, предложит выбрать там другие клавиши.
preferences-shortcut-state-waiting = Ожидание рабочего стола. Если он показал диалог, ответьте в нём.
preferences-shortcut-state-portal = Зарегистрировано в рабочем столе как { $trigger }.
preferences-shortcut-state-grab = Зарегистрировано как { $keys }.
preferences-shortcut-state-manual = Этот рабочий стол не даёт Glyphkeel занять клавиши самому. Добавьте в настройках клавиатуры рабочего стола сочетание, которое запускает эту команду:
preferences-shortcut-state-refused = Запрос к рабочему столу отклонён, поэтому сочетание выключено. Включите его, чтобы запрос повторился, или добавьте в настройках клавиатуры рабочего стола сочетание, которое запускает эту команду:
preferences-shortcut-unavailable = Сочетание клавиш относится к настольному приложению.
preferences-shortcut-try-again = Спросить снова
# On Windows, where Glyphkeel registers the keys itself.
preferences-shortcut-first-time-windows = Glyphkeel сам регистрирует клавиши, пока работает. Если их уже использует другая программа, выберите другие клавиши.
preferences-shortcut-state-taken = Эти клавиши уже использует другая программа, поэтому сочетание выключено. Выберите другие клавиши.
