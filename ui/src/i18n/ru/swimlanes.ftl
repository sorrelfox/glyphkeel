# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Board swimlanes: bands across the columns, one for each value of a field.

# The toolbar's choice of what the lanes group the cards by.
board-lanes = Дорожки
board-lanes-label = Дорожки: { $by }
lanes-by-none = Нет
lanes-by-parent = Эпик или родитель
lanes-by-priority = Приоритет
lanes-by-label = Метка
lanes-by-sprint = Спринт
lanes-by-type = Тип
lanes-by-project = Проект
# The section of the select custom fields; their names are the person's own words.
lanes-by-fields = Настраиваемые поля

# The lane of the cards without a value, by what the lanes group by.
swimlane-empty = { $by ->
        [parent] Без родителя
        [priority] Без приоритета
        [label] Без метки
        [sprint] Бэклог
       *[other] Без значения
    }
# A parent's lane: the parent's key and title.
swimlane-parent = { $key } { $title }
# A completed sprint's lane, which can't take cards.
swimlane-completed = { $name } (завершён)

# A lane as a region, for screen readers.
swimlane-label =
    { $count ->
        [one] Дорожка { $name }, { $count } задача
        [few] Дорожка { $name }, { $count } задачи
        [many] Дорожка { $name }, { $count } задач
       *[other] Дорожка { $name }, { $count } задачи
    }
swimlane-collapse =
    { $count ->
        [one] Свернуть дорожку { $name }, { $count } задача
        [few] Свернуть дорожку { $name }, { $count } задачи
        [many] Свернуть дорожку { $name }, { $count } задач
       *[other] Свернуть дорожку { $name }, { $count } задачи
    }
swimlane-expand =
    { $count ->
        [one] Развернуть дорожку { $name }, { $count } задача
        [few] Развернуть дорожку { $name }, { $count } задачи
        [many] Развернуть дорожку { $name }, { $count } задач
       *[other] Развернуть дорожку { $name }, { $count } задачи
    }
# One column of a lane, for screen readers.
swimlane-cell =
    { $count ->
        [one] { $lane }, { $column }: { $count } задача
        [few] { $lane }, { $column }: { $count } задачи
        [many] { $lane }, { $column }: { $count } задач
       *[other] { $lane }, { $column }: { $count } задачи
    }

# Why a card can't be dropped into a lane.
swimlane-refused-closed = Карточки нельзя переносить в дорожку { $lane }: спринт завершён.
swimlane-refused-own-parent = { $key } нельзя поместить в её собственную дорожку: задача не может быть родителем самой себя.
swimlane-refused-other-project = { $key } нельзя поместить в дорожку { $lane }: родитель должен быть в том же проекте, что и задача.
swimlane-refused-project = { $key } нельзя поместить в дорожку { $lane }: задача переносится в другой проект через своё меню, а не перетаскиванием.

# Moving a card with swimlanes: the lane is said with the column.
swimlane-move-done = { $key } перенесена в колонку { $column } дорожки { $lane }
swimlane-drag-over = { $key } над колонкой { $column } дорожки { $lane }.
swimlane-drag-end = { $key } отпущена в колонке { $column } дорожки { $lane }.
swimlane-drag-instructions = Чтобы взять задачу, нажмите Пробел. Стрелками переносите её между колонками, а за верх или низ колонки – в дорожку выше или ниже. Нажмите Пробел ещё раз, чтобы отпустить её, или Escape для отмены.
card-move-to-lane = Перенести в дорожку
