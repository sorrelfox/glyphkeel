<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Translating Glyphkeel

Every word Glyphkeel shows comes from [Fluent](https://projectfluent.org/)
files. English is the source; each translation is a folder named by its
language code next to the English one.

| Set | English | Russian |
| --- | --- | --- |
| The app's interface | `ui/src/i18n/en/*.ftl` | `ui/src/i18n/ru/` |
| The engine's messages (errors, Today, the wiki, dates) | `crates/gk-engine/i18n/en/engine.ftl` | `crates/gk-engine/i18n/ru/` |
| The query language's messages | `crates/gk-query/i18n/en/query.ftl` | `crates/gk-query/i18n/ru/` |
| The command line's text | `crates/gk-cli/i18n/en/cli.ftl` | `crates/gk-cli/i18n/ru/` |
| The command line's help of commands and options | `crates/gk-cli/i18n/en/ops.ftl` (generated) | `crates/gk-cli/i18n/ru/ops.ftl` |
| The MCP server's text | `crates/gk-mcp/i18n/en/mcp.ftl` | `crates/gk-mcp/i18n/ru/` |
| The desktop app's dialogs, notifications and tray menu | `crates/gk-app/i18n/en/app.ftl` | `crates/gk-app/i18n/ru/` |

## Rules

- Keep every message ID, and add none. Keep every placeable (`{ $name }`):
  a translation may move it, or use it in a selector, but never drop it or
  invent one.
- Use the language's plural categories. Russian has `one` (1, 21, 31…),
  `few` (2–4, 22–24…), `many` (0, 5–20, 25…) and `other` (fractions), so a
  `[one]` variant always shows the number: `[one] { $count } задача`. To say
  "one" in words for exactly 1, add an exact key: `[1] Одна задача`.
- Never glue words together in code, and don't split a sentence over
  messages. When a placeable is a word whose gender or case matters, select
  on a placeable that names its kind, or rephrase so the word stands alone
  ("Удалено: { $name }").
- Words in backquotes are commands, options, values or query syntax:
  keep them as they are. So are the names of MCP tools, command-line flags,
  `JSON` keys and the query language's words.
- The files under `crates/` are read by the program's own renderer, which
  knows plain placeables, string literals and selections on a number or on
  an exact value. Keep each variant on one line there, and use no functions
  (`NUMBER()`, `DATETIME()`).
- `ops.ftl` in English is written by `cargo xtask gen` from the operation
  catalog: never edit it. Its translation is kept by hand with the same IDs.
  When the catalog changes, `cargo xtask check-text` names the IDs that a
  translation lacks (a warning), no longer needs or whose placeables changed
  (errors); update the translation by those IDs.

## Checks

`cargo xtask check-text` compares every translation with English. These are
errors, and fail it:

- a message ID, or a file, that English doesn't have, or a message twice;
- other placeables or message references than English's, or other words in
  backquotes;
- a selection without exactly one default variant;
- a line that isn't Fluent, or braces that don't close.

A message English has and a translation lacks is a warning: the check lists
each one with their count and still passes, because the program shows the
English message in its place, one message at a time, and new English text
lands before its translations. When you translate, run
`cargo xtask check-text --strict-translations`: it fails on those too, so a
translation you hand in is complete. `pnpm test:flow layout` opens every main screen in
English and in Russian at the window's smallest size and a medium one: no
missing messages, no page that scrolls sideways, no toolbar cut off, and axe
finds nothing. `pnpm test:flow pseudo` shows text that doesn't come from the
message files. The unit tests render every Russian message with the numbers
0, 1, 2, 5 and 21 (`pnpm vitest run src/i18n/`, `cargo test -p gk-engine --test
i18n`, `cargo test -p gk-cli --test i18n`).

To add a language, copy each `en/` folder under the language's code, list the
files in `ui/src/i18n/i18n.ts`, and add the crate files to the translations of
each crate's `Messages` (`with_translations`); `LOCALES` in
`ui/tests/layout/layout.spec.ts` adds it to the layout checks.

## Russian glossary

Interface text speaks to the person with lower-case «вы», in the infinitive
for buttons and menu items («Сохранить», «Удалить задачу»), and in sentence
case. Typography: «ёлочки» for quotes, an en dash with spaces for a dash, «ё»
where it belongs.

| English | Russian | Notes |
| --- | --- | --- |
| task | задача | |
| subtask | подзадача | |
| project | проект | |
| sub-project | подпроект | |
| folder | папка | |
| workspace | рабочее пространство | short form «пространство» where space is tight |
| board | доска | |
| column | колонка | in the list, also a table's column |
| card | карточка | |
| swimlane, lane | дорожка | |
| list | список | |
| sprint | спринт | |
| backlog | бэклог | |
| version (release) | версия | |
| roadmap | дорожная карта | |
| Gantt chart | диаграмма Ганта | |
| calendar | календарь | |
| baseline | базовый план | |
| milestone | веха | |
| epic | эпик | |
| story | история | |
| bug | ошибка | |
| kind of work (task type) | тип работы | |
| status | статус | |
| priority | приоритет | |
| label | метка | |
| assignee | исполнитель | |
| due date | срок | |
| start date | дата начала | |
| estimate | оценка | |
| time entry | запись времени | |
| timer | таймер | |
| reminder | напоминание | |
| recurrence, repeat | повторение | |
| template | шаблон | |
| preset (of CSV columns) | набор настроек | |
| checklist | чек-лист | |
| comment | комментарий | |
| file, attachment | файл | «вложение» only where both appear |
| link (between tasks) | связь | a hyperlink is «ссылка» |
| custom field | настраиваемое поле | |
| view (saved) | представление | |
| filter | фильтр | |
| query | запрос | |
| query language | язык запросов | |
| search | поиск | |
| dashboard | дашборд | |
| widget | виджет | |
| report | отчёт | |
| burndown | диаграмма сгорания | |
| burn-up | диаграмма выполнения | |
| cumulative flow | накопительная диаграмма | |
| cycle time | время цикла | |
| lead time | время выполнения | |
| WIP limit | лимит WIP | |
| automation | автоматизация | |
| rule | правило | |
| trigger | триггер | |
| action | действие | |
| agent | агент | an AI client working through MCP |
| agent session | сеанс агента | |
| agent brief (wiki) | вводная для агентов | |
| approval | одобрение | |
| proposal | предложение | |
| profile (agent's rights) | профиль | |
| wiki | вики | indeclinable |
| page | страница | |
| revision | версия | of a description or a page |
| history | история | |
| activity | активность | |
| change | изменение | |
| revert, undo | откатить, отменить | «откатить» for history, «отменить» for the last action |
| trash | корзина | |
| archive | архив | |
| backup | резервная копия | |
| restore | восстановить | |
| import, export | импорт, экспорт | |
| mirror (folder) | зеркало | |
| repository | репозиторий | |
| branch, commit | ветка, коммит | |
| passphrase | парольная фраза | |
| encrypted | зашифрованный | |
| lock | блокировка | |
| Today | Сегодня | the screen |
| My work | Моя работа | the screen |
| digest | сводка | |
| Preferences | Настройки | the app's own, per person |
| workspace settings | параметры пространства | |
| command palette | палитра команд | |
| shortcut | сочетание клавиш | |
| to do, in progress (status categories) | к выполнению, в работе | |
| open, done, cancelled (tasks) | открыта, готова, отменена | agree with «задача» |
| blocked | заблокирована | |
| key (TM-41) | ключ | |
| due today, overdue | на сегодня, просрочена | |
