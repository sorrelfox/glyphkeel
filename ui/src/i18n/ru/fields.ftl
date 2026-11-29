# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Custom fields: their values in the task panel and the list, and the
# Fields page of a project's settings. Field names and options are the
# person's own words and are never translated.

## Values

field-yes = Да
field-no = Нет
field-not-set = Не задано
fields-title = Поля
field-edit = Изменить: { $field }
field-clear = Очистить: { $field }
field-required-note = Обязательное поле: { $field }
field-choose = Выберите вариант
field-open-link = Открыть { $link }

## Kinds

field-kind-text = Текст
field-kind-markdown = Форматированный текст
field-kind-integer = Целое число
field-kind-decimal = Дробное число
field-kind-date = Дата
field-kind-boolean = Да или нет
field-kind-select = Один вариант
field-kind-multi_select = Несколько вариантов
field-kind-url = Ссылка

## The Fields page of project settings

project-settings-fields = Поля
fields-none = Настраиваемых полей пока нет. Добавьте поле, чтобы задавать задачам своё значение, например оценку в story points или клиента.
field-name = Имя поля
field-kind = Тип
field-scope = Проекты
field-scope-project = Этот проект
field-scope-all = Все проекты
field-shared-note = Это поле есть во всех проектах; изменения здесь действуют везде.
field-is-required = Обязательное
field-options = Варианты
field-option-name = Вариант
field-option-add = Добавить вариант
field-option-delete = Удалить вариант { $option }
field-types = Показывать для
field-types-all = Всех типов задач
field-default = По умолчанию
field-default-none = Без значения по умолчанию
field-move-up = Переместить { $field } выше
field-move-down = Переместить { $field } ниже
field-delete = Удалить { $field }
field-delete-confirm = { $count ->
        [0] Удалить { $field }
        [1] Удалить { $field } и его значение в одной задаче
        [one] Удалить { $field } и его значения в { $count } задаче
        [few] Удалить { $field } и его значения в { $count } задачах
        [many] Удалить { $field } и его значения в { $count } задачах
       *[other] Удалить { $field } и его значения в { $count } задачи
    }
field-add = Добавить поле
field-add-name = Имя нового поля
field-add-kind = Тип нового поля
field-add-all-projects = Для всех проектов
field-changed = Поле изменено
field-query-name = В запросах: { $name }
# One custom field in a tooltip; $field is its name (the person's own words), $value its value.
field-summary-line = { $field }: { $value }
