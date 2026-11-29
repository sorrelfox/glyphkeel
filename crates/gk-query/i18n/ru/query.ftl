# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Messages about task queries, in Russian. The engine renders them in English
# for the command line and agents; the app translates them by their ID with
# the same arguments. One message per line; placeables are { $name }.

## Reading the text

query-too-long = Запрос длиннее { $max } символов.
query-too-deep = Слишком глубокая вложенность запроса.
query-unclosed-quote = Кавычка, открытая здесь, нигде не закрыта.
query-unclosed-paren = У «(» здесь нет парной «)».
query-unexpected-paren = Для этой «)» нет «(».
query-empty-group = Внутри скобок ничего нет.
query-condition-after = После «{ $keyword }» нужно условие.
query-condition-before = Перед «{ $keyword }» нужно условие.
query-nothing-to-negate = Сразу после «-» нужно условие, например -label:bug.
query-missing-value = «{ $field }{ $op }» требует значения.
query-unexpected-quote = Кавычка может начинать только значение или фразу; поставьте перед ней пробел.
query-text-after-quote = Поставьте запятую или пробел после закрывающей кавычки.
query-empty-range-end = У диапазона должны быть оба конца, например 1h..4h.

## Fields and operators

query-unknown-field = Неизвестное поле «{ $field }». Может быть, «{ $suggestion }»?
query-unknown-field-plain = Неизвестное поле «{ $field }». Чтобы искать текст с двоеточием, заключите его в кавычки.
query-unknown-custom-field = Нет настраиваемого поля «{ $field }». Может быть, «{ $suggestion }»?
query-unknown-custom-field-plain = Нет настраиваемого поля «{ $field }». Настраиваемые поля: { $choices }.
query-no-custom-fields = Нет настраиваемого поля «{ $field }»: в рабочем пространстве пока нет настраиваемых полей.
query-operator = «{ $op }» не применяется к { $field }. Используйте { $usage }.
query-no-range = { $field } не принимает диапазоны. Используйте { $usage }.
query-range-operator = Диапазон работает только с «:», например { $field }:1h..4h.
query-none-operator = «none» работает только с «:» и «!=».
query-equals-text = «=» не применяется к { $field }. Используйте { $field }:слово.

## Values

query-bad-date = Даты пишутся как 2026-12-31 или как today, +7d, this-week.
query-bad-duration = «{ $value }» – не длительность. Пишите 90m, 1.5h, 1h30m или 2d.
query-bad-number = «{ $value }» – не целое число.
query-bad-days = «{ $value }» – не число дней, например 3d или -1d.
query-bad-commit = «{ $value }» – не хеш коммита: от 4 до 64 шестнадцатеричных цифр, достаточно начала хеша.
query-bad-decimal = «{ $value }» – не число: пишите его с точкой, например 2.5.
query-bad-percent = «{ $value }» – не процент от 0 до 100.
query-bad-key = «{ $value }» – не ключ задачи вида TM-41.
query-bad-project = «{ $value }» – не ключ проекта вида TM или TM/* с подпроектами.
query-bad-choice = «{ $value }» – не значение поля { $field }. Используйте одно из: { $choices }.
query-bad-choice-suggest = «{ $value }» – не значение поля { $field }. Может быть, «{ $suggestion }»?
query-was-value = was: требует поле и значение, например was:status:Review.
query-history-none = «none» нельзя искать в истории. Для задач, у которых сейчас нет поля { $field }, используйте { $field }:none.
query-history-field = { $history }: не ищет по «{ $field }». Используйте одно из: { $choices }.
query-history-field-suggest = { $history }: не ищет по «{ $field }». Может быть, «{ $suggestion }»?
query-during-none = during: требует даты. Для задач без дат используйте is:unscheduled.
query-empty-value = { $field } требует непустого значения.
query-in-files-or = in:files указывает, где искать все слова запроса, поэтому не может быть одной из частей OR.

## Sorting

query-sort-placement = sort: может встречаться только один раз и вне скобок.
query-sort-empty = sort: требует поле, например sort:due.
query-sort-unknown = Нельзя сортировать по «{ $field }». Может быть, «{ $suggestion }»?
query-sort-unknown-plain = Нельзя сортировать по «{ $field }». Поля для сортировки: { $choices }.
query-sort-relevance = Для сортировки по релевантности нужны слова для поиска.
query-sort-negated = sort: нельзя отрицать.

## Names in the workspace

query-unknown-status = Нет статуса «{ $value }». Статусы: { $choices }.
query-unknown-type = Нет типа «{ $value }». Типы: { $choices }.
query-unknown-label = Нет метки «{ $value }». Метки: { $choices }.
query-unknown-version = Нет версии «{ $value }». Версии: { $choices }.
query-unknown-sprint = Нет спринта «{ $value }». Спринты: { $choices }.
query-unknown-project = Нет проекта «{ $value }». Проекты: { $choices }.
query-unknown-status-none = Нет статуса «{ $value }»: в рабочем пространстве пока нет статусов.
query-unknown-type-none = Нет типа «{ $value }»: в рабочем пространстве пока нет типов.
query-unknown-label-none = Нет метки «{ $value }»: в рабочем пространстве пока нет меток.
query-unknown-version-none = Нет версии «{ $value }»: в рабочем пространстве пока нет версий.
query-unknown-sprint-none = Нет спринта «{ $value }»: в рабочем пространстве пока нет спринтов.
query-unknown-project-none = Нет проекта «{ $value }»: в рабочем пространстве пока нет проектов.
query-unknown-task = Задачи { $value } нет.

## The values a field takes, as the query field's completion shows them
# Placeables hold the query's own words and examples, which stay as they are.

query-values-key = ключ задачи, например { $example }
query-values-project = ключ проекта; { $example } добавляет его подпроекты
query-values-title = слова в названии; { $equals } – точное название
query-values-text = слова в названии, описании, комментариях или прикреплённых файлах
query-values-description = слова в описании
query-values-comment = слова в комментарии
query-values-status = названия статусов
query-values-category = { $categories }; { $groups }
query-values-type = названия типов задач
query-values-priority = { $order }
query-values-label = названия меток или { $none }
query-values-version = названия версий или { $none }
query-values-sprint = названия спринтов, { $active } или { $none }
query-values-parent = ключ задачи или { $none }
query-values-under = ключ задачи: её подзадачи любой глубины
query-values-blocks = ключ задачи или { $any }
query-values-blocked-by = ключ задачи или { $any }
query-values-relates = ключ задачи или { $any }
query-values-duplicates = ключ задачи или { $any }
query-values-start = дата, { $today }, { $ahead }, { $week } или { $none }
query-values-due = дата, { $today }, { $ahead }, { $week } или { $none }
query-values-during = дата, { $week } или диапазон, например { $range }: промежуток от { $start } до { $due } пересекается с ним
query-values-created = дата, { $today }, { $back }, { $month }
query-values-edited = дата: изменились собственные поля задачи
query-values-updated = дата: изменилось что угодно в задаче
query-values-closed = дата или { $none }
query-values-estimate = длительность, например { $examples }, или { $none }
query-values-spent = длительность
query-values-remaining = длительность: оценка минус учтённое время
query-values-progress = процент, { $plain } или { $percent }
query-values-slack = рабочие дни резерва на критическом пути, например { $example }; отрицательное при опоздании
query-values-slip = на сколько дней позже, чем в новейшем базовом плане или в том, который называет { $baseline }, например { $late } или { $early }
query-values-baseline = название базового плана проекта задачи
query-values-commit = хеш коммита или его первые символы (не меньше 4)
query-values-author = { $me }, { $agent } или имя агента
query-values-claimed = имя агента или { $any }
query-values-comments = число
query-values-files = число
query-values-subtasks = число
query-values-is = флаг
query-values-has = часть задачи
query-values-was = поле и значение, которые задача имела когда-либо: { $example }
query-values-changed = поле, которое изменилось; с датами – когда: { $example }
query-values-changed-by = { $me }, { $agent } или имя агента: кто изменил поля задачи
query-values-in = где искать слова: { $only } – только внутри прикреплённых файлов, { $never } – никогда там

## The values a custom field takes, by its kind

query-values-custom-text = слова в тексте; { $equals } – точный текст; { $none }
query-values-custom-url = часть ссылки; { $equals } – точная ссылка; { $none }
query-values-custom-integer = целое число, диапазон, например { $range }, или { $none }
query-values-custom-decimal = число, например { $example }, диапазон или { $none }
query-values-custom-date = дата, { $today }, { $ahead }, { $week } или { $none }
query-values-custom-boolean = { $yes } или { $no }
query-values-custom-select = названия вариантов или { $none }
