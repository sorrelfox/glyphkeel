# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Messages of the engine's search, Today and wiki operations and of dates,
# in Russian. The engine renders them in English for the command line and
# agents and adds the message's ID and arguments to the error, so the app
# can show its own translation. One message per line; placeables are
# { $name }.

## Lists

list-limit = Запросите от 1 до { $max } элементов за раз.
list-group-field-and-grouping = Группируйте по полю или по настраиваемому полю, но не по обоим сразу.
list-group-field-unknown = Нет настраиваемого поля «{ $field }» для группировки.
list-group-field-kind = Списки можно группировать по полям выбора и полям «да/нет», а поле «{ $field }» не относится ни к тем, ни к другим.
list-cursor = Это не курсор с предыдущей страницы.

## Search

search-empty = Введите, что нужно найти.

## Dates

date-invalid = «{ $text }» — не дата. Пишите 2026-12-31 или today, fri, next mon, in 3d, +3d.

## Revisions

revision-not-found = У этого текста нет версии «{ $revision }».

## Wiki

wiki-title-empty = У страницы должен быть заголовок.
wiki-title-too-long = Длина заголовка — { $length } симв., а предел — { $max }.
wiki-title-reserved = Заголовок страницы не может содержать «{ $char }»: этот знак используется в ссылках на страницы.
wiki-title-taken = В проекте { $project } уже есть страница «{ $title }».
wiki-page-not-found = В проекте { $project } нет страницы «{ $page }».
wiki-page-id-not-found = Нет страницы с ID { $page }.
wiki-project-needed = Укажите проект страницы «{ $page }» или ID страницы.
wiki-parent-loop = Страницу нельзя поместить в саму себя или в одну из вложенных в неё страниц.
wiki-parent-other-project = Родительская страница «{ $page }» находится в другом проекте.
wiki-too-deep = Глубина вложенности страниц — не более { $max }.
wiki-sibling-not-found = «{ $page }» — не соседняя с этой страница.
wiki-body-and-edits = Укажите новый текст или правки, но не то и другое сразу.

## Trash

trash-tasks-count = Укажите от 1 до { $max } задач.
trash-items-count = Укажите от 1 до { $max } элементов корзины.
trash-item-not-found = В корзине нет ничего с ID { $item }.
trash-project-needs-full = Для удаления проекта нужен полный профиль.
trash-project-count = { $count ->
        [1] В проекте { $project } и его подпроектах одна задача, а не { $expected }; ничего не удалено.
        [one] В проекте { $project } и его подпроектах { $count } задача, а не { $expected }; ничего не удалено.
        [few] В проекте { $project } и его подпроектах { $count } задачи, а не { $expected }; ничего не удалено.
        [many] В проекте { $project } и его подпроектах { $count } задач, а не { $expected }; ничего не удалено.
       *[other] В проекте { $project } и его подпроектах { $count } задачи, а не { $expected }; ничего не удалено.
    }
trash-project-count-hint = Проверьте проект ещё раз и повторите с верным числом.
task-day-limit = { $count ->
        [1] За последние 24 часа этот сеанс создал одну задачу; агент может создавать { $max } в сутки.
        [one] За последние 24 часа этот сеанс создал { $count } задачу; агент может создавать { $max } в сутки.
        [few] За последние 24 часа этот сеанс создал { $count } задачи; агент может создавать { $max } в сутки.
        [many] За последние 24 часа этот сеанс создал { $count } задач; агент может создавать { $max } в сутки.
       *[other] За последние 24 часа этот сеанс создал { $count } задачи; агент может создавать { $max } в сутки.
    }
task-day-limit-hint = { $hours ->
        [1] Подождите час, прежде чем создавать новые, или попросите человека создать их.
        [one] Подождите { $hours } час, прежде чем создавать новые, или попросите человека создать их.
        [few] Подождите { $hours } часа, прежде чем создавать новые, или попросите человека создать их.
        [many] Подождите { $hours } часов, прежде чем создавать новые, или попросите человека создать их.
       *[other] Подождите { $hours } часа, прежде чем создавать новые, или попросите человека создать их.
    }
trash-call-limit = { $count ->
        [1] В корзину попал бы один элемент; ваш профиль разрешает { $max } за вызов.
        [one] В корзину попал бы { $count } элемент; ваш профиль разрешает { $max } за вызов.
        [few] В корзину попали бы { $count } элемента; ваш профиль разрешает { $max } за вызов.
        [many] В корзину попали бы { $count } элементов; ваш профиль разрешает { $max } за вызов.
       *[other] В корзину попали бы { $count } элемента; ваш профиль разрешает { $max } за вызов.
    }
trash-call-limit-hint = Удаляйте меньше элементов за один вызов.
trash-hour-limit = { $count ->
        [1] За последний час этот сеанс переместил в корзину один элемент; ваш профиль разрешает { $max } в час.
        [one] За последний час этот сеанс переместил в корзину { $count } элемент; ваш профиль разрешает { $max } в час.
        [few] За последний час этот сеанс переместил в корзину { $count } элемента; ваш профиль разрешает { $max } в час.
        [many] За последний час этот сеанс переместил в корзину { $count } элементов; ваш профиль разрешает { $max } в час.
       *[other] За последний час этот сеанс переместил в корзину { $count } элемента; ваш профиль разрешает { $max } в час.
    }
trash-hour-limit-hint = { $seconds ->
        [1] Подождите секунду, прежде чем удалять дальше.
        [one] Подождите { $seconds } секунду, прежде чем удалять дальше.
        [few] Подождите { $seconds } секунды, прежде чем удалять дальше.
        [many] Подождите { $seconds } секунд, прежде чем удалять дальше.
       *[other] Подождите { $seconds } секунды, прежде чем удалять дальше.
    }
trash-needs-full-hint = Попросите человека сделать это или разрешить полный профиль.
trash-item-not-found-hint = Посмотрите содержимое корзины через list_trash или `glyphkeel trash list`.
trash-restore-task-first = Это нельзя восстановить отдельно: задача { $container }, к которой оно относится, тоже в корзине.
trash-restore-page-first = Эту страницу нельзя восстановить отдельно: содержащая её страница «{ $container }» тоже в корзине.
trash-restore-project-first = Это нельзя восстановить отдельно: проект { $container }, к которому оно относится, тоже в корзине.
trash-restore-owner-first = Этот файл нельзя восстановить отдельно: то, к чему он прикреплён, тоже в корзине.
trash-restore-file-first = Эта версия не может вернуться сама по себе: её файл «{ $container }» в корзине. Сначала восстановите файл.
trash-purge-all-agents = Агенты удаляют навсегда только указанные элементы; очищает всю корзину человек.
trash-purge-all-agents-hint = Укажите элементы для удаления в `items`.
trash-purge-all-and-items = Укажите элементы или всю корзину, но не то и другое сразу.
trash-restore-first-hint = Сначала восстановите то, что его содержит; тогда вернётся и оно.

## Backups

backup-storage = Не удалось создать или прочитать резервную копию: { $error }
backup-check-failed = Новая резервная копия не прошла проверку целостности SQLite и не сохранена.
backup-safety-failed = { $count ->
        [1] Это изменение затрагивает один элемент, а страховочная резервная копия перед крупными изменениями агентов не создалась, поэтому ничего не изменено: { $error }
        [one] Это изменение затрагивает { $count } элемент, а страховочная резервная копия перед крупными изменениями агентов не создалась, поэтому ничего не изменено: { $error }
        [few] Это изменение затрагивает { $count } элемента, а страховочная резервная копия перед крупными изменениями агентов не создалась, поэтому ничего не изменено: { $error }
        [many] Это изменение затрагивает { $count } элементов, а страховочная резервная копия перед крупными изменениями агентов не создалась, поэтому ничего не изменено: { $error }
       *[other] Это изменение затрагивает { $count } элемента, а страховочная резервная копия перед крупными изменениями агентов не создалась, поэтому ничего не изменено: { $error }
    }
backup-safety-failed-hint = Проверьте, что в папке резервных копий есть место и в неё можно писать, и повторите попытку.
backup-safety-pending = { $count ->
        [1] Перед изменением одного элемента нужна страховочная резервная копия.
        [one] Перед изменением { $count } элемента нужна страховочная резервная копия.
        [few] Перед изменением { $count } элементов нужна страховочная резервная копия.
        [many] Перед изменением { $count } элементов нужна страховочная резервная копия.
       *[other] Перед изменением { $count } элемента нужна страховочная резервная копия.
    }
backup-not-found = Нет резервной копии «{ $name }».
backup-not-found-hint = Посмотрите список резервных копий: `glyphkeel backup list`.
backup-restore-app-only = { $op } доступно только в приложении.
backup-restore-app-open = Это рабочее пространство открыто в приложении, поэтому его нельзя восстановить из командной строки.
backup-restore-app-open-hint = Восстановите его из приложения или сначала закройте приложение.
backup-copy-failed = Не удалось скопировать { $path }: { $error }
backup-restore-damaged = Резервная копия «{ $name }» повреждена, её нельзя восстановить.
backup-restore-missing-files = { $count ->
        [1] В резервной копии «{ $name }» не хватает одного из сохранённых файлов, её нельзя восстановить.
        [one] В резервной копии «{ $name }» не хватает { $count } сохранённого файла, её нельзя восстановить.
        [few] В резервной копии «{ $name }» не хватает { $count } сохранённых файлов, её нельзя восстановить.
        [many] В резервной копии «{ $name }» не хватает { $count } сохранённых файлов, её нельзя восстановить.
       *[other] В резервной копии «{ $name }» не хватает { $count } сохранённого файла, её нельзя восстановить.
    }
backup-folder-not-absolute = «{ $path }» — не полный путь; укажите путь от корня, например /home/me/Backups.
backup-folder-inside-workspace = { $path } находится внутри папки самого рабочего пространства; выберите папку вне её.
backup-folder-unwritable = Не удаётся записывать резервные копии в { $path }: { $error }

## Calendar feeds

calendar-feed-not-found = Нет календарной ленты «{ $id }».
calendar-folder-missing = Папки { $path } не существует; выберите существующую.
calendar-feed-name = У календарной ленты должно быть имя длиной от 1 до 100 символов.
calendar-feed-query-long = Запрос слишком длинный; уложитесь в 2000 символов.
calendar-feed-too-many = У одного человека может быть не более { $max } календарных лент.
calendar-feed-plaintext = Рабочее пространство зашифровано, а файл ленты — нет: любой, кто может читать папку, прочтёт в нём названия задач. Разрешите это или скройте названия.

## Calendar feed text, as calendar programs show it

calendar-event-task = { $key } { $title }
calendar-event-milestone = ◆ { $key } { $title }
calendar-event-hidden = Срок задачи { $key }
calendar-event-version = Версия { $name } ({ $project })
calendar-event-version-hidden = Срок версии в { $project }
calendar-event-sprint = Спринт { $name } ({ $project })
calendar-event-sprint-hidden = Спринт в { $project }
calendar-description-status = Статус: { $status }
calendar-description-priority = Приоритет: { $priority ->
        [low] низкий
        [normal] обычный
        [high] высокий
        [urgent] срочный
       *[other] { $priority }
    }
calendar-description-label = Метка: { $label }
calendar-description-open = Открыть в Glyphkeel: { $link }

## Schedule (the Gantt chart)

schedule-scope-needed = Укажите `project`, `query` или оба.
schedule-window-reversed = `to` раньше, чем `from`.
schedule-too-many = В графике было бы { $count } задач с датами, а показывается не более { $max }. Сузьте выборку запросом.
schedule-starts-before-blocker = { $task } начинается { $start }, раньше, чем заканчивается { $blocker } ({ $end }).
schedule-dependency-loop = { $task } входит в цикл задач, блокирующих друг друга (задач в цикле: { $count }).
schedule-starts-before-parent = { $task } начинается { $start }, раньше родительской задачи { $parent }, которая начинается { $parent_start }.
schedule-ends-after-parent = { $task } заканчивается { $end }, позже срока родительской задачи { $parent } ({ $parent_due }).
schedule-overdue = Срок { $task } был { $due }.
schedule-no-due-date = { $task } начинается { $start }, но не имеет срока.
schedule-move-loop = { $count ->
        [1] { $task } блокирует саму себя, поэтому зависящие от этой задачи задачи нельзя сдвинуть.
        [one] { $task } входит в цикл задач, блокирующих друг друга (задач в цикле: { $count }), поэтому зависящие от этой задачи задачи нельзя сдвинуть.
        [few] { $task } входит в цикл задач, блокирующих друг друга (задач в цикле: { $count }), поэтому зависящие от этой задачи задачи нельзя сдвинуть.
        [many] { $task } входит в цикл задач, блокирующих друг друга (задач в цикле: { $count }), поэтому зависящие от этой задачи задачи нельзя сдвинуть.
       *[other] { $task } входит в цикл задач, блокирующих друг друга (задач в цикле: { $count }), поэтому зависящие от этой задачи задачи нельзя сдвинуть.
    }
schedule-move-loop-hint = Сначала удалите одну из связей цикла через unlink_tasks.
schedule-dependent-archived = { $task } зависит от этой задачи, но остаётся на месте, потому что её проект { $project } в архиве.
schedule-preview-date = { $field }: нужна дата в виде ГГГГ-ММ-ДД.
schedule-preview-reversed = Дата начала позже срока.
schedule-target-unknown = «{ $target }» — не дата, не ключ задачи и не версия проекта.
schedule-target-no-date = У { $target } нет срока, поэтому критический путь нельзя отсчитать от него.
schedule-pinned-conflict = { $task } запланирована вручную, но { $blocker } сдвинула бы её на { $earliest }, поэтому изменение отклонено.
schedule-pinned-conflict-hint = Перенесите { $task } сами, открепите её (update_task с `pinned: false`) или сначала измените связь.
workdays-none = Выберите хотя бы один рабочий день недели.
holiday-name-long = Название праздника – не более { $max } симв.
holiday-taken = { $day } уже праздник.
holiday-not-found = В этом календаре нет праздника «{ $holiday }».
holiday-file-unreadable = Не удалось прочитать { $path }: { $error }
holiday-file-large = { $path } слишком велик для списка праздников.
holiday-file-empty = В { $path } нет событий с датами.
baseline-not-found = Нет базового плана «{ $baseline }».
baseline-not-found-hint = Укажите базовый план проекта из `project` по имени или ID; их перечисляет baseline.list.
baseline-name-taken = У проекта уже есть базовый план «{ $baseline }».
baseline-name-taken-hint = Выберите другое имя или сначала переименуйте или удалите тот базовый план.
baseline-needs-project = Базовый план относится к одному проекту: укажите `project` вместе с `baseline`.
git-repository-not-found = Здесь не связан репозиторий «{ $repository }».
git-repository-not-found-hint = Укажите связанный с проектом репозиторий по ID, имени или папке на этом компьютере; их перечисляет git.get.
git-repository-linked = Репозиторий { $path } уже связан с { $project }.
git-repositories-max = С проектом можно связать не более { $max } репозиториев.
git-missing = Не удалось запустить Git: { $error }
git-missing-hint = Установите git или убедитесь, что программа `git` есть в PATH.
git-not-a-repository = { $path } не находится в репозитории Git.
git-failed = Git отказал: { $error }
git-folder-missing = Папки { $path } не существует.
git-no-folder-here = У него нет папки на этом компьютере: выберите её, чтобы читать его здесь.
git-no-device-settings = Эта программа не хранит папки репозиториев.
git-device-settings-write = Не удаётся сохранить папку репозитория в { $path }: { $error }
git-path-length = Папка репозитория — от 1 до { $max } символов.
git-web-base = Нельзя использовать этот веб-адрес: { $error }
git-web-both = Для веб-страницы нужны и её вид (`web_kind`), и её адрес (`web_base`).
git-template = Нельзя использовать этот шаблон имени ветки: { $error }
start-status-or-keep = Укажите `status` или `no_status`, но не оба.
automation-too-many-keywords = У правила не более { $max } ключевых слов.
automation-keyword = «{ $keyword }» не может быть ключевым словом: нужно от 1 до 40 символов в одной строке.
gantt-layout-table = Ширина таблицы — от { $min } до { $max } пикселей.
gantt-layout-column = В таблице диаграммы есть только эти колонки: { $columns }.
gantt-layout-width = Ширина колонки — от { $min } до { $max } пикселей.

## Export and import

transfer-rejected-hint = Ничего не импортировано. Экспортируйте данные снова или проверьте, откуда взялся архив.
transfer-not-an-archive = Это не читаемый архив: { $detail }
transfer-unreadable = Не удалось прочитать архив: { $detail }
transfer-encrypted = Элемент архива { $path } зашифрован средствами zip, а Glyphkeel такое не читает.
transfer-passphrase-needed = { $path } — зашифрованный экспорт. Введите парольную фразу, с которой он создан.
transfer-passphrase-needed-hint = Это парольная фраза рабочего пространства, из которого сделан экспорт, на момент экспорта.
transfer-encrypted-damaged = Зашифрованный экспорт { $path } повреждён или изменён.
transfer-encrypt-plain-workspace = Шифровать экспорт может только зашифрованное рабочее пространство.
transfer-encrypt-folder = Зашифрованный экспорт — это один файл .zip, а не папка.
transfer-encrypt-folder-hint = Выберите файл .zip или отключите шифрование для этого экспорта.
transfer-file-write-failed = Не удалось записать { $path }: { $error }
transfer-file-exists = { $path } уже существует. Выберите другое имя для зашифрованного экспорта.
transfer-bad-path = У элемента архива «{ $path }» небезопасный путь.
transfer-link = Элемент архива «{ $path }» — ссылка или специальный файл.
transfer-duplicate = В архиве дважды встречается «{ $path }».
transfer-duplicate-entries = В архиве два элемента с одинаковым именем.
transfer-too-many-entries = В архиве более { $max } элементов.
transfer-too-large = Общий размер элементов архива — более { $max } байт.
transfer-too-many-records = В архиве более { $max } записей.
transfer-entry-too-large = Элемент архива { $path } больше { $max } байт.
transfer-bomb = Элемент архива { $path } распаковывается в гораздо больший объём, чем бывает у настоящих данных.
transfer-size-mismatch = Размер элемента архива { $path } не совпадает с указанным в архиве.
transfer-missing = В архиве нет { $path }.
transfer-unexpected = Элемент архива { $path } не входит в структуру архива.
transfer-format = Это не архив этой программы (его формат — «{ $format }»).
transfer-version-newer = Версия формата архива — { $version }; эта версия программы читает версию { $supported }. Обновите программу, чтобы импортировать его.
transfer-version-unknown = Версия формата архива { $version } неизвестна; эта версия программы читает версию { $supported }.
transfer-hash = Содержимое { $path } не совпадает с контрольной суммой в манифесте.
transfer-unlisted = Элемента архива { $path } нет в манифесте.
transfer-json = { $path }, строка { $line }, содержит ошибку: { $detail }
transfer-line-too-long = { $path }, строка { $line }, слишком длинная.
transfer-counts = В манифесте указано «{ $what }»: { $said }, а в архиве — { $found }.
transfer-invalid-manifest-project = { $path }: ID или ключ проекта отличается от манифеста.
transfer-invalid-utf8 = { $path } — не текст в UTF-8.
transfer-invalid-stray-description = { $path } не является описанием ни одной задачи в архиве.
transfer-invalid-id = { $path }, строка { $line }: «{ $value }» — не ID.
transfer-invalid-id-twice = { $path }, строка { $line }: ID { $id } используется дважды.
transfer-invalid-rank = { $path }, строка { $line }: «{ $value }» — не позиция сортировки.
transfer-invalid-color = { $path }, строка { $line }: «{ $value }» — не цвет.
transfer-invalid-icon = { $path }, строка { $line }: «{ $value }» — не значок проекта.
transfer-invalid-project = { $path }: у проекта должны быть имя и состояние.
transfer-invalid-no-statuses = { $path }: у проекта должны быть статусы и типы задач.
transfer-invalid-project-parent = { $path }: проект является собственным родителем.
transfer-invalid-project-nesting = { $path }: подпроекты образуют цикл.
transfer-invalid-task-project = { $path }, строка { $line }: задача относится к другому проекту.
transfer-invalid-task-number = { $path }, строка { $line }: номер задачи { $number } не уникален.
transfer-invalid-task-status = { $path }, строка { $line }: статус или тип не принадлежит проекту.
transfer-invalid-field = { $path }, строка { $line }: настраиваемое поле { $value } некорректно: неизвестный вид, имя без букв и цифр или имя либо ID указаны дважды.
transfer-invalid-field-value = { $path }, строка { $line }: значение настраиваемого поля { $value } не относится к полям проекта или не является текстом либо числом.
transfer-invalid-task-label = { $path }, строка { $line }: метка { $label } не принадлежит проекту.
transfer-invalid-version = { $path }, строка { $line }: версия «{ $version }» некорректна (имя, статус, общий доступ или даты) или её имя используется дважды.
transfer-invalid-sprint = { $path }, строка { $line }: спринт «{ $sprint }» некорректен (имя, состояние, цель или даты), его имя используется дважды или активен второй спринт.
transfer-invalid-baseline = { $path }, строка { $line }: базовый план «{ $baseline }» некорректен (имя, кто его сохранил или даты задачи) или его имя используется дважды.
transfer-invalid-automation = { $path }, строка { $line }: правило автоматизации «{ $rule }» некорректно (имя, позиция, участники или действия) или его имя используется дважды.
transfer-invalid-dashboard = { $path }, строка { $line }: дашборд «{ $dashboard }» некорректен (имя, позиция, описание, участник или виджеты) или его имя используется дважды.
transfer-invalid-title = { $path }, строка { $line }: заголовок пустой или слишком длинный.
transfer-invalid-description-size = { $path }, строка { $line }: описание больше 1 МБ.
transfer-invalid-link-target = { $path }, строка { $line }: связь не ведёт ни к одной другой задаче в архиве.
transfer-invalid-link-kind = { $path }, строка { $line }: «{ $kind }» — не вид связи.
transfer-invalid-task-nesting = { $path }, строка { $line }: подзадачи вложены слишком глубоко или по кругу.
transfer-invalid-task-parent = { $path }, строка { $line }: родительской задачи нет в проекте.
transfer-invalid-comment-task = { $path }, строка { $line }: задачи комментария нет в проекте.
transfer-invalid-comment-reply = { $path }, строка { $line }: комментарий не отвечает ни на один комментарий своей задачи.
transfer-invalid-time-task = { $path }, строка { $line }: задачи записи времени нет в проекте.
transfer-invalid-page-project = { $path }, строка { $line }: страница относится к другому проекту.
transfer-invalid-page-title = { $path }, строка { $line }: некорректный заголовок страницы.
transfer-invalid-page-slug = { $path }, строка { $line }: адрес страницы пустой или слишком длинный.
transfer-invalid-page-nesting = { $path }, строка { $line }: страницы вложены слишком глубоко или по кругу.
transfer-invalid-two-briefs = { $path }, строка { $line }: у проекта одна страница с инструкциями для агентов, а не две.
transfer-invalid-two-homes = { $path }, строка { $line }: у вики одна главная страница, а не две.
transfer-invalid-page-parent = { $path }, строка { $line }: родительской страницы нет в проекте.
transfer-invalid-revision-owner = { $path }, строка { $line }: владельца версии нет в проекте.
transfer-invalid-revision-size = { $path }, строка { $line }: версия больше 1 МБ.
transfer-invalid-file-owner = { $path }, строка { $line }: владельца вложения нет в проекте.
transfer-invalid-file-missing = { $path }, строка { $line }: файла вложения нет в архиве.
transfer-invalid-file-name = { $path }, строка { $line }: имя вложения пустое или слишком длинное.
transfer-invalid-file-versions = { $path }, строка { $line }: версии файла не сходятся: номер повторяется, содержимого нет в архиве или нет текущей версии с содержимым файла.
transfer-keys-taken = { $count ->
        [1] Ключ проекта { $keys } уже занят в этом рабочем пространстве.
        [one] Ключи проектов уже заняты в этом рабочем пространстве: { $keys }.
        [few] Ключи проектов уже заняты в этом рабочем пространстве: { $keys }.
        [many] Ключи проектов уже заняты в этом рабочем пространстве: { $keys }.
       *[other] Ключи проектов уже заняты в этом рабочем пространстве: { $keys }.
    }
transfer-keys-taken-hint = Задайте каждому новый ключ в `keys` (старый и новый); пробный запуск их перечислит.
transfer-key-unknown = В архиве нет проекта с ключом { $key }.
transfer-key-invalid = «{ $key }» — некорректный ключ проекта.
transfer-write-failed = Не удалось записать { $path }: { $error }
transfer-archive-write-failed = Не удалось записать архив: { $error }
transfer-stored-file-missing = В рабочем пространстве нет сохранённого файла { $sha256 }, поэтому экспорт остановлен.

## Activity and revert

activity-to-before-from = Последний день раньше первого.
revert-no-group = Такой группы в истории нет.
revert-already = Это уже откачено.
revert-imported = Это пришло из импортированного архива.
revert-deleted-for-good = Изменённый объект («{ $entity }») удалён навсегда.
revert-deleted = Удалённый объект («{ $entity }») нельзя вернуть откатом.
revert-not-yet = Изменения поля «{ $field }» («{ $entity }») пока нельзя откатить.
revert-changed-since = Поле «{ $field }» («{ $entity }») с тех пор снова изменилось.
revert-app-only-setting = Это изменило настройку, которую меняет только человек, в приложении.
revert-proposal = Здесь записано только решение о предложенном изменении, которое остаётся как есть.

## The pipeline

op-app-only = { $op } доступно только в приложении.

## Values

value-day-format = «{ $text }» — не дата: нужен формат ГГГГ-ММ-ДД, например 2026-12-01.
value-day-not-in-calendar = { $text } — такого дня нет в календаре.
value-day-out-of-range = Дата вне диапазона лет от 1 до 9999.
value-day-start-after-due = Дата начала { $start } позже срока { $due }.
value-recurrence-interval = Интервал должен быть от 1 до { $max }.
value-recurrence-month-day = День месяца должен быть от 1 до 31 или -1 для последнего дня.
value-recurrence-week-of-month = Неделя месяца должна быть от 1 до 5 или -1 для последней.
value-recurrence-month = Месяц должен быть от 1 до 12.
value-recurrence-day-and-weekday = Укажите день месяца или день недели в месяце, но не оба.
value-recurrence-parts = { $unit ->
        [day] Правило, которое повторяется раз в несколько дней, не может приходиться на выбранные дни недели, дни месяца или месяцы.
        [week] Еженедельное правило приходится на дни недели, а не на дни месяца или месяцы.
        [month] Ежемесячное правило приходится на день месяца или день недели в месяце, а не на выбранные дни недели или месяцы.
       *[other] Ежегодное правило приходится на день или день недели в месяце, а не на выбранные дни недели.
    }
value-recurrence-completion-pattern = Правило, которое повторяется от завершения, не может приходиться на выбранные дни.
value-recurrence-until-before-start = Правило заканчивается { $until }, раньше, чем начинается ({ $start }).
value-recurrence-count = Число повторений должно быть от 1 до { $max }.
value-recurrence-text = «{ $text }» — не правило: напишите, например, every monday, every 2 weeks on mon and thu, monthly on the last fri или 3 days after done.
value-duration-empty = Введите длительность, например 90m, 1.5h, 1:30, 2d или 1w.
value-duration-malformed = «{ $text }» — не длительность: пишите, например, 90m, 1.5h, 1:30, 2d, 1w или 1h 30m.
value-duration-missing-unit = Для «{ $text }» нужна единица: m, h, d или w (например, { $text }m или { $text }h).
value-duration-repeated-unit = В «{ $text }» одна и та же единица указана дважды.
value-duration-too-long = «{ $text }» — слишком большая длительность.
value-duration-units = В рабочем дне от 1 до 24 часов, а в неделе от 1 до 7 дней, а не { $hours } и { $days }.
value-file-name-empty = Имя файла пустое.
value-file-base64 = Данные — некорректный Base64 (символ { $position }).
value-id-malformed = «{ $text }» — не ID: нужны 32 шестнадцатеричные цифры, можно с дефисами.
value-id-length = ID занимает 16 байт, а не { $length }.
value-key-length = Ключ проекта — от { $min } до { $max } символов; в «{ $key }» их { $length }.
value-key-first-letter = Ключ проекта начинается с буквы A–Z; «{ $key }» — нет.
value-key-character = Ключ проекта состоит только из заглавных букв A–Z и цифр 0–9; в «{ $key }» есть «{ $char }».
value-task-key-shape = «{ $key }» — не ключ задачи: нужны ключ проекта, дефис и номер, например TM-41.
value-task-number = «{ $key }» — не номер задачи: нужно целое число от 1.
value-not-one-of = { $what ->
        [priority] «{ $value }» — не приоритет; допустимые значения: { $expected }.
        [status-category] «{ $value }» — не категория статуса; допустимые значения: { $expected }.
        [kind-of-actor] «{ $value }» — не вид участника; допустимые значения: { $expected }.
        [program] «{ $value }» — не программа; допустимые значения: { $expected }.
        [colour] «{ $value }» — не цвет; допустимые значения: { $expected }.
        [type-glyph] «{ $value }» — не значок типа; допустимые значения: { $expected }.
        [project-icon] «{ $value }» — не значок проекта; допустимые значения: { $expected }.
       *[other] «{ $value }» — недопустимое значение; допустимые значения: { $expected }.
    }
value-edit-empty = В правке { $index } нет текста для поиска.
value-edit-not-found = Текст правки { $index } не найден.
value-edit-ambiguous = Текст правки { $index } встречается несколько раз ({ $count }); добавьте больше текста вокруг.
value-rank-malformed = «{ $text }» — не позиция сортировки: нужно от 1 до { $max } символов 0-9 и a-z, не все нули.
value-rank-no-room = Между «{ $lower }» и «{ $upper }» не помещается ни одна позиция; список нужно перераспределить.
value-text-empty = { $what ->
        [title] Заголовок пустой.
        [name] Имя пустое.
        [description] Описание пустое.
        [comment] Комментарий пустой.
        [body] Текст пустой.
       *[other] Текст пустой.
    }
value-text-too-long = { $what ->
        [title] Длина заголовка — { $length } симв., а предел — { $max }.
        [name] Длина имени — { $length } симв., а предел — { $max }.
        [description] Длина описания — { $length } симв., а предел — { $max }.
       *[other] Длина текста — { $length } симв., а предел — { $max }.
    }
value-text-too-long-bytes = { $what ->
        [description] Размер описания — { $length } байт, а предел — { $max }.
        [comment] Размер комментария — { $length } байт, а предел — { $max }.
        [body] Размер текста — { $length } байт, а предел — { $max }.
       *[other] Размер текста — { $length } байт, а предел — { $max }.
    }
value-field-kind = «{ $text }» — не вид поля: используйте text, markdown, integer, decimal, date, boolean, select, multi_select или url.
value-field-query-name = В имени поля «{ $text }» должна быть хотя бы одна буква или цифра.
value-field-integer = «{ $text }» — не целое число.
value-field-number = «{ $text }» — не число: пишите с точкой, например 2.5.
value-field-date = «{ $text }» — не дата: нужен формат ГГГГ-ММ-ДД, например 2026-12-01.
value-field-boolean = «{ $text }» — не «да» или «нет»: используйте true или false.
value-field-url = «{ $text }» — не ссылка: она должна начинаться со схемы, например https:// или mailto:.
value-field-option = «{ $text }» — не вариант поля «{ $field }»: используйте один из вариантов: { $choices }.
value-field-too-long = Длина значения — { $length }, а предел — { $max }.
value-field-empty = Значение пустое; чтобы удалить его, очистите поле.
value-page-title-reserved = Заголовок страницы не может содержать «{ $char }».
value-log-zero = Запишите хотя бы одну минуту.
value-log-over-a-day = { $minutes } мин. — это больше суток; записывайте время за каждый день, когда шла работа.
value-log-note-too-long = Длина заметки — { $length } симв., а предел — { $max }.
value-reminder-too-early = Напоминание может прийти не раньше чем за { $max } дн. до срока.

## Looking things up

lookup-project-not-found = Нет проекта «{ $project }».
lookup-project-not-found-hint = Используйте ключ проекта из list_projects (`glyphkeel project list`).
lookup-status-not-found = В проекте { $project } нет статуса «{ $name }».
lookup-type-not-found = В проекте { $project } нет типа задач «{ $name }».
lookup-label-not-found = В проекте { $project } нет метки «{ $name }».
project-archived = Проект { $project } в архиве, поэтому его нельзя изменить.
project-archived-hint = Сначала верните его из архива.
project-wiki-off = В проекте { $project } вики отключена, поэтому её страницы нельзя изменить.
project-wiki-off-hint = Сначала включите вики в настройках проекта.
task-not-found = Нет задачи «{ $task }».
task-not-found-hint = Ключи задач выглядят как TM-41.
task-version-changed = { $task } изменилась с тех пор, как вы её прочли: её версия — { $version }, а не { $expected }.
task-version-changed-hint = Прочтите её снова и повторите изменение, если оно ещё нужно.

## Placing items in order

place-one-target = Укажите только одно из `before`, `after` и `at`.
place-bad-neighbour = Элемент нельзя поставить рядом с самим собой или рядом с элементом из другого списка.

## Tasks

task-get-count = Запросите от 1 до { $max } задач за раз.
task-context-depth = Запросите от 0 до { $max } уровней подзадач.
task-context-size = Запросите от { $min } до { $max } байт.
task-move-check-count = Проверяйте от 1 до { $max } задач за раз.
project-no-statuses = В проекте { $project } нет статусов; сначала добавьте статус.
project-no-types = В проекте { $project } нет типов задач; сначала добавьте тип.
task-parent-other-project = Родительская задача { $task } должна быть в том же проекте.
task-new-parent-other-project = Родительская задача новой задачи должна быть в том же проекте.
task-parent-loop = { $task } не может быть подзадачей самой себя или своей подзадачи.
task-too-deep = Подзадачи вкладываются не глубже { $max } уровней; здесь получилось бы { $levels }.
task-not-in-column = { $task } не в целевой колонке.
task-not-a-subtask = { $task } — не подзадача, поэтому у неё нет места, которое можно изменить.
task-not-a-subtask-hint = Сначала сделайте её подзадачей: update_task с `parent`.
task-not-a-sibling = { $task } — не другая подзадача того же родителя.
task-subtask-where = Укажите, куда поместить подзадачу.
task-subtask-where-hint = Передайте `before` или `after` с ключом другой подзадачи или `at`.
field-given-and-cleared = { $field }: поле одновременно задано и очищено.
task-description-and-edits = Укажите новое описание или правки к нему, но не то и другое сразу.
task-base-revision-alone = base_revision указывается вместе с новым описанием.
task-description-conflict = С вашей базовой версии кто-то изменил те же строки описания. Описание осталось в их редакции; ваш текст сохранён как копия конфликта { $copy }.
task-progress-range = Прогресс — от 0 до 100.
task-open-subtasks = { $count ->
        [1] У { $task } ещё есть одна открытая подзадача.
        [one] У { $task } ещё есть { $count } открытая подзадача.
        [few] У { $task } ещё есть { $count } открытые подзадачи.
        [many] У { $task } ещё есть { $count } открытых подзадач.
       *[other] У { $task } ещё есть { $count } открытой подзадачи.
    }
task-still-blocked = { $task } всё ещё заблокирована: { $blockers }.
task-still-blocked-outside = { $task } всё ещё заблокирована задачей вне проекта, в котором вы работаете.
task-open-duplicates = { $count ->
        [1] { $task } закрыта, но её дубликат { $duplicates } ещё открыт. Используйте close_duplicates при переносе, чтобы закрыть и его.
        [one] { $task } закрыта, но её дубликаты ещё открыты: { $duplicates }. Используйте close_duplicates при переносе, чтобы закрыть и их.
        [few] { $task } закрыта, но её дубликаты ещё открыты: { $duplicates }. Используйте close_duplicates при переносе, чтобы закрыть и их.
        [many] { $task } закрыта, но её дубликаты ещё открыты: { $duplicates }. Используйте close_duplicates при переносе, чтобы закрыть и их.
       *[other] { $task } закрыта, но её дубликаты ещё открыты: { $duplicates }. Используйте close_duplicates при переносе, чтобы закрыть и их.
    }
task-label-left-off = Метки «{ $label }» нет в { $project }, она не добавлена.
task-status-fallback = Статуса «{ $status }» нет в { $project }; задачи с ним теперь в статусе «{ $target }».
task-type-fallback = Типа «{ $type }» нет в { $project }; задачи этого типа теперь имеют тип «{ $target }».
storage-task-no-project = У задачи должен быть проект.
storage-task-no-number = У задачи должен быть номер.

## Projects

project-parent-or-top = Укажите `parent` или `top_level`.
place-say-where = Укажите, куда: `before`, `after` или `at`.
project-key-taken = Ключ { $key } уже используется проектом — сейчас или раньше.
project-key-taken-hint = Выберите другой ключ; старые ключи остаются зарезервированными, чтобы ссылки работали.
project-key-unavailable = Ключ { $key } здесь использовать нельзя.
project-key-unavailable-hint = Выберите другой ключ.
project-parent-last-level = Проекты вкладываются не глубже { $max } уровней; { $project } уже на последнем уровне.
project-parent-loop = { $project } нельзя поместить в него самого или в один из его подпроектов.
project-move-too-deep = Проекты вкладываются не глубже { $max } уровней; внутри { $parent } для { $project } понадобилось бы { $levels }.
project-not-a-sibling = На новом месте { $sibling } — не соседний с { $project } проект.
project-inside-archived = { $project } находится внутри проекта в архиве; верните из архива тот проект.
project-name-taken = В проекте { $project } уже есть «{ $name }».

## Statuses, task types and labels

status-wip-limit = Лимит WIP — 1 или больше.
status-wip-min = Минимум WIP — 1 или больше.
status-wip-min-above-limit = Минимум WIP ({ $min }) не может быть больше лимита WIP ({ $limit }).
status-needs-name = Новому статусу нужно имя.
status-last-one = В проекте должен быть хотя бы один статус.
status-delete-move-to = { $count ->
        [1] В «{ $status }» одна задача; укажите, в какой статус её перенести.
        [one] В «{ $status }» { $count } задача; укажите, в какой статус их перенести.
        [few] В «{ $status }» { $count } задачи; укажите, в какой статус их перенести.
        [many] В «{ $status }» { $count } задач; укажите, в какой статус их перенести.
       *[other] В «{ $status }» { $count } задачи; укажите, в какой статус их перенести.
    }
status-move-to-same = Задачи нужно перенести в другой статус.
type-needs-name = Новому типу задач нужно имя.
type-delete-default = «{ $type }» — тип по умолчанию; сначала сделайте типом по умолчанию другой.
type-delete-move-to = Укажите, какой тип получат задачи.
type-move-to-same = Задачи должны получить другой тип.
label-needs-name = Новой метке нужно имя.

## Bulk changes

bulk-set-and-shift = Укажите { $field } или его сдвиг, но не то и другое.
bulk-date-invalid = «{ $text }» — не дата. Пишите 2026-12-31 или today, fri, next mon, +3d.
bulk-shift-invalid = «{ $text }» — не сдвиг. Пишите +2d, -1w, +1m или +1y.
bulk-keys-or-query = Укажите ключи задач или запрос.
bulk-keys-and-query = Укажите ключи или запрос, но не то и другое.
bulk-no-changes = Укажите, что изменить.
bulk-too-many = Массовое изменение охватывает не более { $max } задач, а здесь их { $count }.
bulk-too-many-hint = Сузьте запрос или внесите изменение частями.
bulk-expected-count = Чтобы внести изменение, передайте expected_count — число из предпросмотра.
bulk-count-changed = { $expected ->
        [1] Предпросмотр был для одной задачи, а теперь их { $count }.
        [one] Предпросмотр был для { $expected } задачи, а теперь их { $count }.
        [few] Предпросмотр был для { $expected } задач, а теперь их { $count }.
        [many] Предпросмотр был для { $expected } задач, а теперь их { $count }.
       *[other] Предпросмотр был для { $expected } задачи, а теперь их { $count }.
    }
bulk-count-changed-hint = Снова просмотрите изменение и проверьте задачи.

## Claims

claim-override-needs-full = Чтобы снять захват { $task } агентом { $agent }, нужен полный профиль.
claim-taken = { $task } захвачена агентом { $agent } до { $until }.
claim-taken-hint = Выберите другую задачу, дождитесь окончания захвата или спросите человека.
claim-person = Задачи захватывают только сеансы агентов; человеку захваты никогда не мешают.
claim-status-or-keep = Укажите `status` или `keep_status`.
claim-lease-range = Захват длится от 1 до { $max } минут.

## Links

link-task-gone = Одной из связанных задач больше нет, поэтому связь нельзя вернуть.
link-to-itself = Задачу нельзя связать с самой собой.
link-to-subtask = { $task } и { $other } — задача и её собственная подзадача; их нельзя связать.
link-loop = Эта связь создала бы цикл задач, блокирующих друг друга.
link-lag-blocks-only = Задержку можно задать только для связи «блокирует».
link-lag-range = Задержка — от 0 до { $max } дней.
link-not-a-subtask = { $task } — не подзадача другой задачи.
link-not-found = Между { $task } и { $other } нет такой связи.
link-not-found-hint = get_task с include ["links"] перечисляет связи задачи.

## Boards and views

board-column-not-found = На доске { $project } нет колонки «{ $column }».
board-hide-done-range = Укажите от 0 до { $max } дней.
board-card-field = Карточки не могут показывать «{ $field }».
board-colour-rules-max = У доски может быть не более { $max } правил цвета.
board-colour-rule-empty = Правилу цвета нужен запрос.
board-card-custom-field = В { $project } нет настраиваемого поля «{ $field }», чтобы показать его на карточках.
board-lane-field-needed = Для дорожек по настраиваемому полю нужен `lane_field`: одно из полей выбора проекта.
board-lane-field-unknown = В { $project } нет поля выбора «{ $field }» для группировки дорожек.
view-field-name = Каждый элемент — имя поля длиной от 1 до { $max } символов.
list-layout-columns = В раскладке списка не более { $max } колонок.
list-layout-width = Ширина колонки — от { $min } до { $max } пикселей.
list-layout-grouping = Сворачивать группы можно только при группировке по статусу, приоритету, метке, родителю, неделе срока или проекту.
list-layout-collapsed = Список хранит не более { $max } свёрнутых групп на одну группировку, имя каждой — не длиннее { $length } символов.
view-name-taken = Представление «{ $view }» уже есть.
view-name-taken-hint = Выберите другое имя или измените то представление.
view-not-found = Нет представления «{ $view }».
view-not-found-hint = Укажите представление проекта из `project` или его ID.
view-name-ambiguous = Есть несколько представлений «{ $view }» для разных экранов.
view-name-ambiguous-hint = Используйте ID представления из view.list.
view-across-project = Представление общей доски проектов относится ко всему рабочему пространству: не указывайте `project`.
view-folder-across-only = Привязку к папке хранит только представление общей доски проектов.
view-projects-timeline-only = Только представление диаграммы Ганта всего пространства ограничивается выбранными проектами.
view-across-lanes = Общая доска проектов не может группировать дорожки по «{ $lanes }».
board-across-lanes-field = Общая доска проектов не может группировать дорожки по настраиваемому полю: у проектов свои поля.
board-across-view-kind = «{ $view }» — не представление общей доски проектов.

## Versions

version-not-found = Нет версии «{ $version }».
version-not-found-hint = Укажите версию проекта из `project` или её ID; их перечисляет version.list.
version-not-for-project = Задачи { $project } нельзя запланировать на версию «{ $version }»: это не версия проекта и не версия, открытая для него.
version-name-ambiguous = Версия «{ $version }» есть в нескольких проектах.
version-name-ambiguous-hint = Укажите проект в `project` или используйте ID версии.
version-name-taken = У проекта уже есть версия «{ $version }».
version-name-taken-hint = Выберите другое имя или измените ту версию.
version-not-open = { $status ->
        [locked] Версия «{ $version }» заблокирована, в неё нельзя добавлять задачи.
       *[closed] Версия «{ $version }» закрыта, в неё нельзя добавлять задачи.
    }
version-not-open-hint = Выберите открытую версию или сначала снова откройте эту.
version-description-long = Описание версии — не более { $max } символов.
version-dates-order = Дата начала версии не может быть позже её срока.
version-move-needs-close = Открытые задачи можно перенести, только когда версия закрывается: укажите также статус closed.
version-move-to-itself = Выберите другую версию для переноса открытых задач.
version-move-not-shared = { $task } нельзя запланировать на выбранную версию: она не открыта для проекта этой задачи.
task-version-left-off = Версия «{ $version }» недоступна в { $project }, она снята с задачи.

## Sprints

sprint-not-found = Нет спринта «{ $sprint }».
sprint-not-found-hint = Укажите спринт проекта из `project` или его ID; их перечисляет sprint.list.
sprint-name-ambiguous = Спринт «{ $sprint }» есть в нескольких проектах.
sprint-name-ambiguous-hint = Укажите проект в `project` или используйте ID спринта.
sprint-active-needs-project = Чтобы указать активный спринт, задайте проект в `project`.
sprint-none-active = В проекте нет активного спринта.
sprint-none-active-hint = Сначала начните запланированный спринт или укажите спринт.
sprint-name-taken = У проекта уже есть спринт «{ $sprint }».
sprint-name-taken-hint = Выберите другое имя или измените тот спринт.
sprint-name-reserved = Спринт нельзя назвать «{ $name }»: это слово имеет особое значение в запросах.
sprint-goal-long = Цель спринта — не более { $max } символов.
sprint-dates-order = Дата начала спринта не может быть позже даты окончания.
sprint-closed = Спринт «{ $sprint }» завершён, в него нельзя добавлять задачи.
sprint-closed-hint = Выберите запланированный или активный спринт.
sprint-other-project = Спринт «{ $sprint }» не относится к { $project }; задача может быть только в спринте своего проекта.
sprint-task-other-project = { $task } — не задача { $project }; в спринт берутся только задачи его проекта.
sprint-too-many-tasks = Не более { $max } задач за раз.
sprint-no-tasks = Укажите хотя бы одну задачу.
sprint-already-active = Спринт «{ $sprint }» уже активен; в проекте может быть только один активный спринт.
sprint-already-active-hint = Сначала завершите активный спринт.
sprint-start-not-planned = { $state ->
        [active] Спринт «{ $sprint }» уже начат.
       *[closed] Спринт «{ $sprint }» завершён, его нельзя начать снова.
    }
sprint-complete-not-active = { $state ->
        [planned] Спринт «{ $sprint }» ещё не начат, поэтому его нельзя завершить.
       *[closed] Спринт «{ $sprint }» уже завершён.
    }
sprint-move-to-itself = Выберите другой спринт или бэклог для переноса открытых задач.
sprint-move-not-planned = { $state ->
        [active] Спринт «{ $sprint }» активен; открытые задачи можно перенести только в запланированный спринт или бэклог.
       *[closed] Спринт «{ $sprint }» завершён; открытые задачи можно перенести только в запланированный спринт или бэклог.
    }
sprint-delete-active = Спринт «{ $sprint }» активен, поэтому его нельзя удалить.
sprint-delete-active-hint = Сначала завершите его; открытые задачи можно вернуть в бэклог.
sprint-burndown-not-started = Спринт «{ $sprint }» ещё не начат, поэтому диаграммы сгорания нет.
task-sprint-left-off = Задача вышла из спринта «{ $sprint }»: спринт относится к одному проекту, а она перенесена в { $project }.

## Stored data that can't be read

storage-link-broken = Записанная связь повреждена.
storage-copy-not-made = Копия не создана.
storage-value-type = У записанного значения неверный тип.
storage-unknown-field = { $entity }.{ $field } — не записываемое поле.
storage-status-id = ID статуса повреждён.
storage-task-id = ID задачи повреждён.

## Storage

storage-busy = Рабочее пространство занято: другая программа держит блокировку; повторите попытку.
storage-busy-hint = Другая программа пишет в рабочее пространство; повторите чуть позже.
storage-upgraded = Пока эта программа (версия схемы { $expected }) работала, рабочее пространство обновили до версии схемы { $found }; перезапустите её.
storage-upgraded-hint = Перезапустите программу; теперь нужна более новая версия.
storage-replaced = Пока эта программа работала, рабочее пространство восстановили из резервной копии; перезапустите её.
storage-replaced-hint = Перезапустите программу; рабочее пространство восстановлено из резервной копии.
storage-too-new = У рабочего пространства версия схемы { $found }, а эта программа поддерживает только до { $supported }; установите более новый Glyphkeel.
storage-too-new-hint = Установите версию Glyphkeel, создавшую это рабочее пространство, или более новую.
storage-needs-upgrade = У рабочего пространства версия схемы { $found }, сначала его нужно обновить до { $current }.
storage-needs-upgrade-hint = Откройте приложение один раз, чтобы обновить рабочее пространство, или выполните `glyphkeel migrate`.
storage-invalid-name = «{ $name }» не может быть именем рабочего пространства: используйте буквы, цифры, пробелы, «-» или «_», не более 64 символов.
storage-not-a-workspace = { $path } — не база данных рабочего пространства Glyphkeel.
storage-no-wal = { $path } находится в файловой системе без поддержки журнала упреждающей записи; используйте локальный диск.
storage-no-data-dir = Нет папки данных, где искать рабочее пространство: домашняя папка не задана.
storage-closed = Рабочее пространство закрыто.
storage-migration = Не удалось обновить рабочее пространство до версии схемы { $version }: { $error }
storage-corrupt = В базе данных рабочего пространства некорректные данные: { $error }
storage-io = Не удалось использовать { $path }: { $error }
storage-sqlite = Ошибка базы данных: { $error }
storage-json = Не удалось прочитать или записать данные в JSON: { $error }
storage-passphrase-required = { $path } зашифровано: нужна парольная фраза.
storage-passphrase-required-hint = Введите парольную фразу или задайте её в переменной окружения GLYPHKEEL_PASSPHRASE.
storage-passphrase-wrong = Парольная фраза не открывает { $path }.
storage-passphrase-wrong-hint = Проверьте парольную фразу и повторите попытку.
storage-encryption-unavailable = Эта сборка Glyphkeel не может открывать и создавать зашифрованные рабочие пространства.
storage-in-use = { $path } открыто в другой программе.
storage-in-use-hint = Закройте другие окна Glyphkeel, команды и серверы агентов, работающие с этим рабочим пространством, и повторите попытку.
encryption-not-encrypted = Рабочее пространство не зашифровано.
encryption-backups-left-plain = { $count ->
        [1] Одну резервную копию не удалось зашифровать, она остаётся читаемой без парольной фразы.
        [one] { $count } резервную копию не удалось зашифровать, она остаётся читаемой без парольной фразы.
        [few] { $count } резервные копии не удалось зашифровать, они остаются читаемыми без парольной фразы.
        [many] { $count } резервных копий не удалось зашифровать, они остаются читаемыми без парольной фразы.
       *[other] { $count } резервной копии не удалось зашифровать, они остаются читаемыми без парольной фразы.
    }
encryption-files-failed = Не удалось преобразовать прикреплённые файлы: { $error }
encryption-files-left = { $count ->
        [1] Один прикреплённый файл не удалось преобразовать, он оставлен как был. Он повреждён, или его не открывает ни один известный ключ.
        [one] { $count } прикреплённый файл не удалось преобразовать, он оставлен как был. Он повреждён, или его не открывает ни один известный ключ.
        [few] { $count } прикреплённых файла не удалось преобразовать, они оставлены как были. Они повреждены, или их не открывает ни один известный ключ.
        [many] { $count } прикреплённых файлов не удалось преобразовать, они оставлены как были. Они повреждены, или их не открывает ни один известный ключ.
       *[other] { $count } прикреплённого файла не удалось преобразовать, они оставлены как были. Они повреждены, или их не открывает ни один известный ключ.
    }

## The engine

engine-app-open = Это рабочее пространство уже открыто в другом приложении Glyphkeel.
engine-app-open-hint = Перейдите в открытое окно.
engine-workspace-renaming = Это рабочее пространство переименовывается.
engine-workspace-renaming-hint = Повторите чуть позже, под новым именем.
scope-project-not-found = Проекта «{ $project }», которым ограничен этот вызывающий, не существует.
scope-project-not-found-hint = Запустите сервер агентов с ключом существующего проекта или без проекта.
scope-outside = Изменение выходит за пределы проекта { $project }, которым ограничен этот вызывающий.
scope-outside-hint = Изменять можно только { $project } и его подпроекты; попросите человека внести это изменение.
engine-upgrade-failed-restored = Не удалось обновить рабочее пространство, поэтому оно возвращено в прежнее состояние из резервной копии «{ $name }»: { $error }
engine-upgrade-failed-restored-hint = Ваши данные не изменились. Продолжайте пользоваться прежней версией Glyphkeel и сообщите о проблеме.
engine-upgrade-failed-not-restored = Не удалось обновить рабочее пространство и не удалось вернуть его из резервной копии «{ $name }»: { $error }
engine-upgrade-failed-not-restored-hint = Не открывайте рабочее пространство снова; восстановите резервную копию «{ $name }» из папки резервных копий.
engine-no-operation = Нет операции «{ $op }».
engine-input-unencodable = Не удалось закодировать входные данные: { $error }.
engine-result-unreadable = Не удалось прочитать результат { $op }: { $error }.
engine-upgraded-meanwhile = Пока эта программа работала, более новый Glyphkeel обновил это рабочее пространство.
engine-restart-hint = Перезапустите программу.
engine-profile-refused = Ваш профиль ({ $profile }) не разрешает операции уровня «{ $safety }», например { $op }.
engine-profile-raise-hint = Попросите человека запустить сервер агентов с более высоким --profile.
engine-profile-capped-hint = Это не разрешает параметр пространства «Наибольшие права агента»; спросите человека.
engine-not-confirmed = { $op } нельзя отменить, а действие не подтверждено.
engine-not-confirmed-hint = Подтвердите его в диалоге или передайте --yes в командной строке.

## Undo, redo and revert

history-nothing-to-undo = Нечего отменять.
history-nothing-to-redo = Нечего повторять.
history-undo-blocked = Нельзя отменить: { $reason }
history-redo-blocked = Нельзя повторить: { $reason }
history-revert-no-group = Откат не записал группу истории.

## Input

input-invalid = Некорректные входные данные: { $reason }.
input-invalid-at = Некорректные входные данные в `{ $path }`: { $reason }.
input-schema-hint = Смотрите схему входных данных операции.
input-result-unwritable = Не удалось записать результат в JSON: { $error }.
input-not-an-id = «{ $text }» — не ID.
input-id-hint = ID выглядят так: 0193b2a4-5c6d-7e8f-9a0b-1c2d3e4f5a6b.
input-limit = limit должен быть от 1 до { $max }.
input-cursor-unknown = Этот курсор выдан не этим списком.

## Custom fields

field-not-found = Здесь нет настраиваемого поля «{ $name }».
field-name-taken = Настраиваемое поле «{ $name }» совпало бы с «{ $other }»: имена должны различаться без учёта регистра и знаков препинания.
field-kind-clash = В другом проекте есть настраиваемое поле «{ $name }» вида { $other_kind }; поле с таким именем тоже должно быть вида { $other_kind }, а не { $kind }.
field-options-not-allowed = У поля вида { $kind } нет вариантов; они есть только у полей select и multi_select.
field-needs-options = Полю выбора нужен хотя бы один вариант.
field-options-max = У поля не более { $max } вариантов.
field-option-twice = Вариант «{ $option }» указан дважды.
field-option-unknown = «{ $option }» — не вариант этого поля; его варианты: { $choices }.
field-count-differs = { $count ->
        [1] Поле «{ $field }» заполнено у одной задачи, а не у { $expected }; ничего не удалено.
        [one] Поле «{ $field }» заполнено у { $count } задачи, а не у { $expected }; ничего не удалено.
        [few] Поле «{ $field }» заполнено у { $count } задач, а не у { $expected }; ничего не удалено.
        [many] Поле «{ $field }» заполнено у { $count } задач, а не у { $expected }; ничего не удалено.
       *[other] Поле «{ $field }» заполнено у { $count } задачи, а не у { $expected }; ничего не удалено.
    }
field-value-shape = Задайте полю «{ $field }» строку, число или true/false.
field-one-value = Поле «{ $field }» принимает одно значение, а не список.
field-given-twice = Поле «{ $field }» указано дважды.
field-not-for-type = Поле «{ $field }» показывается только для задач типов { $types }, а не { $type }.
field-required = Поле «{ $field }» обязательно; задайте значение.
field-left-off = Настраиваемого поля «{ $field }» нет в { $project }; его значение не перенесено.
task-move-fields-without-project = Значения настраиваемых полей задаются при переносе в другой проект; чтобы изменить их на месте, отредактируйте задачу.
task-move-changes-with-project = При переносе в другой проект нельзя одновременно менять поля задачи; сначала перенесите её, затем измените поля.
field-required-after-change = Для { $task } нужно значение поля «{ $field }»: { $project } требует его для задач типа { $type }.
field-required-after-change-hint = { $more ->
        [0] Задайте значение в том же изменении или задайте полю значение по умолчанию в настройках проекта.
        [1] Задайте значение ему и ещё одному обязательному полю в том же изменении или задайте полям значения по умолчанию в настройках проекта.
        [one] Задайте значение ему и ещё { $more } обязательному полю в том же изменении или задайте полям значения по умолчанию в настройках проекта.
        [few] Задайте значение ему и ещё { $more } обязательным полям в том же изменении или задайте полям значения по умолчанию в настройках проекта.
        [many] Задайте значение ему и ещё { $more } обязательным полям в том же изменении или задайте полям значения по умолчанию в настройках проекта.
       *[other] Задайте значение ему и ещё { $more } обязательного поля в том же изменении или задайте полям значения по умолчанию в настройках проекта.
    }

## Time zones

time-zone-unknown = «{ $name }» — неизвестный часовой пояс.
time-zone-unknown-hint = Используйте "system" или имя IANA, например "Europe/Berlin".

## History

history-revert-what = Укажите группы истории или сеанс для отката.
history-revert-what-hint = Передайте `groups` (из get_activity) или `session`.
history-no-session = У вас нет сеанса агента.
history-task-holds-subtasks = У задачи теперь есть подзадачи, поэтому её создание нельзя откатить.
history-project-holds-items = В проекте теперь есть задачи или подпроекты, поэтому его создание нельзя откатить.
history-deleted-not-recreated = Удалённый объект («{ $entity }») нельзя создать заново откатом.
history-in-use = { $count ->
        [1] Объект («{ $entity }») используется одной задачей, поэтому его создание нельзя откатить.
        [one] Объект («{ $entity }») используется { $count } задачей, поэтому его создание нельзя откатить.
        [few] Объект («{ $entity }») используется { $count } задачами, поэтому его создание нельзя откатить.
        [many] Объект («{ $entity }») используется { $count } задачами, поэтому его создание нельзя откатить.
       *[other] Объект («{ $entity }») используется { $count } задачи, поэтому его создание нельзя откатить.
    }
## Descriptions, revisions and checklists

description-item-gone = Этого объекта больше нет.
description-task-or-project = Укажите задачу или проект.
wiki-export-what = Укажите страницу для экспорта или проект, чтобы экспортировать всю его вики.
# The link to the list of pages at the top of an exported web page.
wiki-export-contents = Содержание
# The accessible name of the row of links above an exported web page's title.
wiki-export-trail = Страницы выше этой
# Lines a wiki macro shows in an exported web page in place of its result.
wiki-macro-toc-empty = На этой странице пока нет заголовков.
wiki-macro-children-empty = У этой страницы нет подстраниц.
wiki-macro-include-missing = Страницы «{ $page }» для включения нет.
wiki-macro-include-loop = Страница «{ $page }» не включается повторно внутрь самой себя.
wiki-macro-include-too-deep = Страница «{ $page }» не включена: глубина включения – не больше { $max } уровней.
wiki-macro-include-too-many = Страница «{ $page }» не включена: страница включает не больше { $max } страниц.
wiki-macro-tasks-empty = Подходящих задач нет.
wiki-macro-tasks-more = { $count ->
        [1] Подходит ещё одна задача.
        [one] Подходит ещё { $count } задача.
        [few] Подходят ещё { $count } задачи.
        [many] Подходят ещё { $count } задач.
       *[other] Подходят ещё { $count } задачи.
    }
wiki-macro-tasks-error = Список задач не удаётся показать: { $error }
wiki-macro-tasks-unreadable = Не удалось прочитать задачи.
wiki-import-nothing = В папке нет файлов Markdown (`.md`).
wiki-import-not-text = { $path } – не текст в UTF-8.
wiki-import-too-many = Из папки получается страниц: { $count }; за один импорт – не больше { $max }.
wiki-import-too-deep = { $path } вложен слишком глубоко: страницы вкладываются не больше чем на { $max } уровней.
wiki-template-and-body = Укажите либо текст, либо шаблон для начала, но не оба.
wiki-template-not-found = Страницы или шаблона «{ $page }» для начала нет.

## The templates for new wiki pages that come with the program. Their text
## is Markdown, one block per line; a line holding only { "" } is a blank
## line. $date, $title, $project and $version are placeholders the new page
## fills in: keep them, anywhere in the text.

wiki-template-meeting-notes = Протокол встречи
wiki-template-meeting-notes-body = { $date } · { $project }
    { "" }
    ## Участники
    { "" }
    - Имя
    { "" }
    ## Повестка
    { "" }
    1. Тема
    { "" }
    ## Заметки
    { "" }
    ## Решения
    { "" }
    ## Задачи
    { "" }
    - [ ] Что, кто, к какому сроку
wiki-template-decision = Решение
wiki-template-decision-body = - Дата: { $date }
    - Статус: предложено
    - Версия: { $version }
    { "" }
    ## Контекст
    { "" }
    В чём вопрос и почему ответ нужен сейчас?
    { "" }
    ## Варианты
    { "" }
    1. Первый вариант: что говорит за него и против него.
    { "" }
    ## Решение
    { "" }
    Что решено и почему.
    { "" }
    ## Последствия
    { "" }
    Что из-за этого становится проще или сложнее.
wiki-template-runbook = Инструкция
wiki-template-runbook-body = Последняя проверка: { $date }
    { "" }
    ## Назначение
    { "" }
    Для чего эта инструкция и когда ею пользоваться.
    { "" }
    ## Перед началом
    { "" }
    - [ ] Нужные доступы и инструменты
    { "" }
    ## Шаги
    { "" }
    1. Первый шаг
    { "" }
    ## Проверка результата
    { "" }
    ## Если что-то пошло не так
    { "" }
    ## К кому обращаться
wiki-template-retro = Ретроспектива
wiki-template-retro-body = { $date } · { $project } · { $version }
    { "" }
    ## Что прошло хорошо
    { "" }
    -
    { "" }
    ## Что можно улучшить
    { "" }
    -
    { "" }
    ## Чему мы научились
    { "" }
    -
    { "" }
    ## Действия
    { "" }
    - [ ] Что, кто, к какому сроку
wiki-brief-agents = Агенты не могут выбирать или менять страницу с инструкциями для них.
wiki-brief-agents-hint = Попросите человека отметить страницу в приложении или командой `glyphkeel wiki put`.
checklist-one-owner = Укажите что-то одно: задачу (ключ), комментарий или страницу вики.
task-project-gone = Проекта этой задачи больше нет.
revision-not-found-page-hint = Прочитайте страницу снова; передавайте указанную в ней версию.
revision-not-found-task-hint = Прочитайте задачу снова; передавайте её description_revision.
revision-no-such = Версии «{ $revision }» нет.
revision-unreadable = Не удаётся прочитать сохранённую версию.
revision-gone = Сохранённой версии описания больше нет.
edit-empty = Заменяемый текст пуст.
edit-not-in-page = Этого текста нет на странице (правки применяются по порядку).
edit-not-in-description = Этого текста нет в описании (правки применяются по порядку).
edit-ambiguous-page = Этот текст встречается на странице несколько раз ({ $count }); захватите больше текста вокруг него.
edit-ambiguous-description = Этот текст встречается в описании несколько раз ({ $count }); захватите больше текста вокруг него.
edit-page-hint = Прочитайте страницу снова; ничего не изменено.
edit-task-hint = Прочитайте задачу снова; ничего не изменено.
conflict-not-a-copy = Эта версия – не копия конфликта.
conflict-resolved-already = Эта копия конфликта уже разрешена.
conflict-read-task-hint = Прочитайте задачу снова.
conflict-page-changed = Страница снова изменилась после того, как вы её прочитали; ничего не разрешено.
conflict-description-changed = Описание снова изменилось после того, как вы его прочитали; ничего не разрешено.
conflict-changed-hint = Прочитайте описание снова и разрешите копию относительно него.
conflict-use-text-needs-text = Для use_text нужен текст для сохранения.
render-one-source = Укажите ровно что-то одно: source, task, comment, project или revision; либо страницу отдельно или вместе с source или revision.
render-count = За раз можно обработать от 1 до { $max } текстов.
checklist-changed = Чек-лист изменился; отметьте пункт ещё раз. Пункт { $number } звучит как «{ $actual }», а не «{ $expected }».
checklist-changed-hint = Прочитайте чек-лист снова (get_task или get_wiki_page с include ["checklist"]).
checklist-item-needs-text = У пункта должен быть текст.
checklist-no-item = { $count ->
        [1] Пункта { $number } нет; в чек-листе один пункт.
        [one] Пункта { $number } нет; в чек-листе { $count } пункт.
        [few] Пункта { $number } нет; в чек-листе { $count } пункта.
        [many] Пункта { $number } нет; в чек-листе { $count } пунктов.
       *[other] Пункта { $number } нет; в чек-листе { $count } пункта.
    }
checklist-inside-removed = Нельзя добавить пункт внутрь удаляемого пункта.
checklist-nothing-to-change = Нечего менять: укажите toggle, add или remove.

## Comments

comment-not-found = Комментария «{ $comment }» нет.
comment-not-found-hint = ID комментариев выводит get_task с include ["comments"].
comment-task-gone = Задачи этого комментария больше нет.
comment-not-on-task = У этой задачи нет комментария «{ $comment }».
comment-reply-other-task = Ответ должен быть в той же задаче, что и комментарий, на который он отвечает.
comment-gone = Этого комментария больше нет.
comment-version = Комментарий изменился после того, как вы его прочитали: его версия { $version }, а не { $expected }.
comment-version-hint = Прочитайте комментарий снова и повторите изменение.

## Wiki pages

wiki-list-hint = Список страниц выводит list_wiki_pages (`glyphkeel wiki list`).
wiki-project-gone = Проекта этой страницы больше нет.
wiki-no-place = Не найдено место для страницы.
wiki-parent-and-clear = Укажите parent или очистите его, но не то и другое сразу.
wiki-parent-and-top = Укажите родительскую страницу или переместите страницу на верхний уровень, но не то и другое сразу.
wiki-move-nowhere = Укажите, куда поместить страницу: под родительскую страницу, на верхний уровень или на место среди соседних.
wiki-page-gone = Этой страницы больше нет.
wiki-holds-pages = Теперь в странице есть другие страницы, поэтому её создание нельзя откатить.

## Task queries

query-task-limit = Запрашивайте от 1 до { $max } задач за раз.
list-cursor-hint = Передайте next_cursor предыдущей страницы или не указывайте его.

## Proposals

proposal-pending = Изменение ещё не сделано: оно ждёт одобрения человека как предложение { $id }.
proposal-pending-hint = Не отправляйте его снова. get_proposals показывает, одобрил человек его или отклонил и почему; подпишитесь на glyphkeel://proposals, чтобы узнать о решении.
proposal-not-found = Предложения { $id } нет.
proposal-no-own-session = Текущий сеанс есть только у агента.
proposal-too-many = У этого сеанса уже { $max } предложений ждут решения человека.
proposal-too-many-hint = Подождите, пока человек решит по некоторым из них.
proposal-decided = Предложение { $id } больше не ждёт решения: его статус – { $status }.
proposal-being-decided = Предложение { $id } прямо сейчас одобряется этой или другой программой.
proposal-being-decided-hint = Подождите и посмотрите на него снова. Если ничего не меняется, программа, которая его одобряла, остановилась; проверьте в журнале активности, выполнилось ли оно, а затем отклоните его, чтобы убрать.
proposal-expired = Срок предложения { $id } истёк до того, как по нему приняли решение.
proposal-stale = { $count ->
        [1] С момента создания предложения { $id } одно из изменяемых им полей снова изменилось.
        [one] С момента создания предложения { $id } { $count } из изменяемых им полей снова изменилось.
        [few] С момента создания предложения { $id } { $count } из изменяемых им полей снова изменились.
        [many] С момента создания предложения { $id } { $count } из изменяемых им полей снова изменились.
       *[other] С момента создания предложения { $id } { $count } из изменяемых им полей снова изменились.
    }
proposal-stale-hint = Посмотрите на конфликты, затем всё равно одобрите предложение или отклоните его.
proposal-ids-or-session = Укажите предложения по ID или сеанс, но не то и другое сразу.
proposal-none-waiting = Там нет предложений, ждущих решения.
proposal-reason-too-long = Причина – не длиннее { $max } символов.
proposal-read-only-mode = Агенты только для чтения предлагают либо каждое изменение, либо ни одного: используйте off или all_writes.

## Settings

settings-given-and-cleared = { $name }: значение одновременно задано и очищено.
settings-person-only = «{ $name }» меняет только человек – в настройках приложения или в командной строке.
settings-not-a-time = «{ $time }» – не время суток; пишите в виде HH:MM, например 09:00.
settings-out-of-range = { $field } должно быть от { $min } до { $max }; получено { $value }.

## Attached files

file-no-thumbnail = У файла { $name } нет миниатюры: { $error }.
file-no-thumbnail-hint = Миниатюры создаются для изображений PNG, JPEG, GIF и WebP.
file-not-found = Прикреплённого файла «{ $file }» нет.
file-not-found-hint = ID вложений выводят get_task и get_wiki_page с include ["files"].
file-task-gone = Задачи этого файла больше нет.
file-unreadable = Не удаётся прочитать сохранённый файл: { $error }.
file-image-too-large = Изображение больше { $max } МБ, поэтому его содержимое не возвращается.
file-not-text-or-image = Этот файл – не текст и не изображение; возвращаются только его сведения.
file-too-large = Размер файла – { $size } МБ; файлы могут быть не больше { $max } МБ.
file-too-large-hint = Предел задаётся параметром пространства file_max_mb.
file-attach-to-what = Укажите что-то одно, к чему прикрепить файл: `task`, `comment` или `page` вики.
file-project-for-page = `project` указывает проект страницы вики (`page`); для задачи или комментария не указывайте его.
agent-path-name = «{ $path }» в `{ $field }` – не имя файла или путь, которые могут использовать агенты.
agent-path-parent = «{ $path }» в `{ $field }` поднимается на папку выше через «..», а агентам это запрещено.
agent-path-hidden = «{ $path }» в `{ $field }` указывает на скрытый файл или папку, которые агентам использовать нельзя.
agent-path-outside = «{ $path }» в `{ $field }` находится вне папок, доступных агентам.
agent-path-link = «{ $path }» в `{ $field }` ведёт через ссылку за пределы папок, доступных агентам.
agent-path-missing = «{ $path }» в `{ $field }` не найден в папках, доступных агентам: { $error }.
agent-path-hint = Агенты могут использовать файлы в этих папках: { $folders }. Просто имя файла означает папку экспорта пространства ({ $exports }). Добавлять папки может только человек, в разделе Настройки › Агенты и CLI.
file-path-unreadable = Не удаётся прочитать «{ $path }»: { $error }.
file-path-not-a-file = «{ $path }» – не файл.
file-path-or-data = Укажите либо `path`, либо `data_base64` (с `name`).
file-data-needs-name = Для файла, переданного как `data_base64`, нужно `name`.
file-not-stored = Не удаётся сохранить файл: { $error }.
file-task-or-comment = Укажите задачу, комментарий или страницу вики.
file-content-gone = Содержимое файла больше не хранится, поэтому его нельзя вернуть.
file-version-not-found = У файла нет версии { $version } вне корзины.
file-version-not-found-hint = Версии файла перечисляет file.versions, а для файла с несколькими версиями – read_attachment.
file-version-delete-current = Версия { $version } – текущая, поэтому её нельзя удалить.
file-version-delete-current-hint = Сначала восстановите другую версию или удалите весь файл.
file-version-current = Текущую версию файла нельзя переместить в корзину.
file-version-gone = Этой версии файла больше нет.
file-cover-other-task = Файл «{ $file }» прикреплён не к самой этой задаче, поэтому не может быть её обложкой.
file-cover-not-image = Обложкой может быть только изображение PNG, JPEG, GIF или WebP, а не { $mime }.

## Time entries and the timer

work-kind-not-found = Типа работы «{ $kind }» нет.
work-kind-not-found-hint = Типы работы: { $choices }.
work-kind-not-found-none = В пространстве пока нет типов работы; добавить тип можно через work_kind.create.
work-kind-name-taken = Тип работы «{ $kind }» уже есть.
work-kind-name-taken-hint = Выберите другое название или измените этот тип работы.
work-kind-archived = Тип работы «{ $kind }» в архиве.
work-kind-archived-hint = Выберите другой или снова предложите этот через work_kind.update с archived false.
work-kind-in-use = { $count ->
        [1] Тип работы «{ $kind }» используется в одной записи времени или в таймере.
        [one] Тип работы «{ $kind }» используется в { $count } записи времени или в таймере.
        [few] Тип работы «{ $kind }» используется в { $count } записях времени или в таймере.
        [many] Тип работы «{ $kind }» используется в { $count } записях времени или в таймере.
       *[other] Тип работы «{ $kind }» используется в { $count } записи времени или в таймере.
    }
work-kind-in-use-hint = Вместо этого переместите его в архив: он останется в этих записях, но больше не будет предлагаться.
work-kind-gone = Этого типа работы больше нет.
time-entry-not-found = Записи времени «{ $entry }» нет.
time-entry-not-found-hint = ID записей выводит get_task с include ["time"].
time-entry-version = Запись времени изменилась после того, как вы её прочитали: её версия { $version }, а не { $expected }.
time-entry-version-hint = Прочитайте запись снова и повторите изменение.
storage-field-unreadable = Не удаётся прочитать сохранённое значение: { $field }.
time-report-too-long = Отчёт охватывает не больше { $max } дней.
time-report-no-person = Укажите человека: me, agent или имя.
flow-report-too-many-periods = В отчёте не больше { $max } периодов; выберите более короткий диапазон или более длинные периоды.
flow-report-no-actor = Укажите, кто это сделал: me, agent или имя.
flow-report-unknown-type = Ни в одном проекте нет типа задачи «{ $name }».
flow-report-unknown-label = Ни в одном проекте нет метки «{ $name }».
flow-report-unknown-version = Ни в одном проекте нет версии «{ $name }».
timer-unreadable = Не удаётся прочитать сохранённый таймер.
timer-task-trashed = Задача таймера в корзине.
timer-task-trashed-hint = Остановите таймер с `discard`, чтобы отбросить его время.
timer-too-short = Таймер работал меньше полуминуты, поэтому ничего не записано.
timer-too-long = Таймер работал { $duration } – больше суток.
timer-too-long-hint = Остановите его, указав в `duration` отработанное время, или с `discard`.
timer-none = Нет запущенного или приостановленного таймера.
timer-none-hint = Запустите таймер для задачи через timer.start (`glyphkeel timer start KEY`).

## Reminders

reminder-unreadable = Не удаётся прочитать сохранённое напоминание.
reminder-time-with-at = `time` используется вместе с `days_before_due`; укажите время в `at`.
reminder-not-a-moment = «{ $text }» – не момент времени.
reminder-moment-hint = Пишите в виде 2026-11-24 09:00 (местное время) или в формате RFC 3339.
reminder-not-a-time = «{ $time }» – не время суток; пишите в виде HH:MM.
reminder-at-or-days = Укажите либо `at`, либо `days_before_due`.
reminder-at-or-days-hint = Чтобы удалить напоминание, используйте reminder.clear.
reminder-ack-count = Подтверждайте от 1 до { $max } напоминаний за раз.

## The digest

digest-not-a-moment = «{ $text }» – не момент времени и не день.
digest-moment-hint = Момент пишите в виде 2026-11-24 09:00 (местное время) или в формате RFC 3339, а день – например, yesterday, -3d или 2026-11-20.

## Export and import

transfer-store-entry-failed = Не удаётся сохранить { $path }: { $error }.
transfer-store-files-failed = Не удаётся сохранить файлы архива: { $error }.

## Importing a CSV file

csv-unreadable = Не удалось прочитать файл CSV: { $detail }
csv-not-a-file = Это не файл.
csv-too-large = Файл CSV больше { $max } МБ.
csv-bad-encoding = Файл – не корректный текст в кодировке { $encoding } (на байте { $offset }). Выберите другую кодировку.
csv-binary = В файле есть символы NUL: это не текстовый файл или выбрана не та кодировка.
csv-empty = В файле нет строки заголовков.
csv-unterminated = Поле в кавычках, которое начинается в строке { $line }, нигде не заканчивается.
csv-field-too-long = Поле в строке { $line } длиннее { $max } КБ.
csv-too-many-columns = В строке { $line } больше { $max } полей.
csv-too-many-rows = В файле больше { $max } строк; импортируйте его по частям.
csv-bad-header = Название колонки длиннее { $max } символов или содержит управляющие символы.
csv-format-one-character = Разделитель и кавычка – по одному символу каждый, а не «{ $text }».
csv-format-same-character = Разделитель и кавычка должны различаться.
csv-unknown-column = В файле нет колонки «{ $column }».
csv-unknown-target = «{ $target }» – не место, куда можно направить колонку.
csv-unknown-field = В { $project } нет настраиваемого поля «{ $field }».
csv-rows-have-errors = { $count ->
        [1] В одной строке есть ошибки; ничего не импортировано.
        [one] В { $count } строке есть ошибки; ничего не импортировано.
        [few] В { $count } строках есть ошибки; ничего не импортировано.
        [many] В { $count } строках есть ошибки; ничего не импортировано.
       *[other] В { $count } строки есть ошибки; ничего не импортировано.
    }
csv-rows-have-errors-hint = Исправьте строки, измените сопоставление или импортируйте без строк с ошибками.
csv-row-no-title = У строки нет названия.
csv-row-control = Колонка { $column } содержит управляющие символы.
csv-row-extra-fields = { $count ->
        [1] В строке на одно поле больше, чем в строке заголовков; оно пропущено.
        [one] В строке на { $count } поле больше, чем в строке заголовков; они пропущены.
        [few] В строке на { $count } поля больше, чем в строке заголовков; они пропущены.
        [many] В строке на { $count } полей больше, чем в строке заголовков; они пропущены.
       *[other] В строке на { $count } поля больше, чем в строке заголовков; они пропущены.
    }
csv-row-unknown-priority = «{ $value }» – неизвестный приоритет; у задачи не будет приоритета.
csv-row-bad-date = «{ $value }» – не дата; значение пропущено.
csv-row-bad-duration = «{ $value }» – не длительность; значение пропущено.
csv-row-bad-relation = «{ $value }» – неизвестный этой программе тип связи; значение пропущено.
csv-row-start-after-due = Дата начала { $start } позже срока { $due }; дата начала пропущена.
csv-row-unknown-status = В { $project } нет статуса «{ $value }».
csv-row-unknown-type = В { $project } нет типа задачи «{ $value }».
csv-row-unknown-label = В { $project } нет метки «{ $value }».
csv-row-unknown-sprint = В { $project } нет спринта «{ $value }»; задача не попадёт ни в один спринт.
csv-row-parent-not-found = Родитель «{ $value }» – не строка файла и не задача здесь; задача остаётся на верхнем уровне.
csv-row-link-not-found = Связанная задача «{ $value }» – не строка файла и не задача здесь; связь пропущена.
csv-row-duplicate-key = Ключ «{ $value }» также принадлежит строке { $line }; ссылки ведут на ту строку.
csv-preset-not-found = Набора настроек импорта CSV «{ $name }» нет.
csv-preset-name = Название набора настроек – от 1 до { $max } символов в одну строку.
csv-preset-built-in = «{ $name }» – встроенный набор настроек, его нельзя изменить.

## Importing from other tools

import-unreadable = Не удаётся прочитать файл: { $detail }
import-not-a-file = По этому пути нет файла.
import-too-large = Файл больше { $max } МБ.
import-not-utf8 = Файл – не текст в UTF-8 (на байте { $offset }).
import-bad-json = Файл – не тот JSON, который читает этот импорт (строка { $line }): { $detail }
import-bad-zip = Файл – не тот ZIP-архив, который читает этот импорт: { $detail }
import-zip-too-many = В архиве больше { $max } файлов.
import-zip-too-large = Файлы архива вместе больше { $max } МБ.
import-too-many-items = { $max ->
        [1] За один импорт – не больше одного объекта.
        [one] За один импорт – не больше { $max } объекта.
        [few] За один импорт – не больше { $max } объектов.
        [many] За один импорт – не больше { $max } объектов.
       *[other] За один импорт – не больше { $max } объекта.
    }
import-no-file = Укажите экспортированный файл для импорта.
import-path-and-text = Укажите либо файл, либо текст, но не оба.
import-text-markdown-only = Вставленный текст принимает только импорт Markdown.
import-write-back-files = Записать ключи обратно может только импорт Markdown из файлов.
import-project-and-new-key = Укажите либо проект для импорта, либо ключ нового проекта, но не оба.
import-trello-not-a-board = В файле нет списков и карточек: это не экспорт доски Trello.
import-todoist-no-projects = В архиве нет файла CSV проекта Todoist.
import-todoist-columns = В файле нет колонок TYPE и CONTENT: это не экспорт Todoist.
import-todoist-note-without-task = Заметка в строке { $line } файла { $file } стоит раньше любой задачи; она пропущена.
import-markdown-too-many-files = В папке больше { $max } файлов Markdown.
import-write-back-failed = Не удалось записать ключи обратно в файл: { $detail }
import-item-archived = В архиве; пропущено.
import-item-pull-request = Пул-реквест; пропущено.
import-item-already-imported = Начинается с ключа задачи отсюда, значит, уже импортировано раньше; пропущено.
import-item-no-title = У объекта нет названия; пропущено.
import-item-unread-date = «{ $value }» – не дата в понятном этой программе виде; значение сохранено в описании.
import-item-unread-recurrence = «{ $value }» – не повторение в понятном этой программе виде; значение сохранено в описании.
import-source-line = { $file }, строка { $line }
import-comment-by-on = { $author }, { $date }:
import-comment-by = { $author }:
import-comment-on = Написано { $date }:
import-attachments-heading = Вложения
import-github-link = Issue на GitHub #{ $number }
import-original-date = Срок в другой программе: { $value }
import-original-repeat = Повторение в другой программе: { $value }
import-markdown-project = Заметки
csv-preset-too-many = В пространстве не больше { $max } наборов настроек.
csv-preset-too-many-columns = Набор настроек сопоставляет не больше { $max } колонок.

## Thumbnails (reasons inside file-no-thumbnail)

thumb-unsupported = для { $mime } миниатюры не создаются
thumb-too-large = изображение слишком большое ({ $width } × { $height } пикселей)
thumb-not-cached = не удаётся кешировать миниатюру: { $error }
thumb-unreadable = не удаётся прочитать сохранённый файл: { $error }

## Drafts

draft-title-long = Название черновика – не больше { $max } символов.

## The workspaces in the data folder

workspace-exists = Рабочее пространство «{ $name }» уже есть.
workspace-not-found = Рабочего пространства «{ $name }» нет.
workspace-name-invalid = «{ $name }» не может быть названием рабочего пространства.
workspace-name-invalid-hint = Используйте буквы, цифры, пробелы, «-» и «_», не больше 64 символов.
workspace-in-use = Рабочее пространство «{ $name }» используется другой программой Glyphkeel: сервером агентов (`glyphkeel mcp`) или ещё выполняющейся командой.
workspace-in-use-hint = Остановите сервер агентов или дождитесь завершения команды, затем повторите попытку.
workspace-in-use-app = Рабочее пространство «{ $name }» открыто в приложении Glyphkeel.
workspace-in-use-app-hint = Переключите приложение на другое пространство или закройте его, затем повторите попытку.
workspace-rename-failed = Не удалось переименовать рабочее пространство «{ $name }»: { $error }
workspace-choice-no-folder = Нет папки для личных настроек: домашняя папка не задана.
workspace-choice-not-saved = Не удалось запомнить выбранное рабочее пространство: { $error }

## Recurring tasks

recurrence-rule-missing = Укажите, как повторяется задача: `text` (every monday) или `every`.
recurrence-number-range = Число вне допустимого диапазона.
recurrence-weekday-missing = Укажите день недели для недели месяца.
recurrence-ahead-from-completion = Повторения, отсчитываемые от выполнения, можно создавать только после закрытия последнего.
recurrence-days-ahead = Создавайте повторения не больше чем на { $max } дней вперёд.
recurrence-task-closed = Задача { $task } закрыта; повторяющейся можно сделать только открытую задачу.
recurrence-no-dates = У правила нет дат: оно заканчивается раньше первой.
recurrence-not-recurring = Задача { $task } не повторяется.
recurrence-unreadable = Не удаётся прочитать правило повторения задачи.
recurrence-no-more = У правила задачи { $task } больше нет дат.
# Lists of names, as in "Monday, Wednesday and Friday": two items; the
# first item and the rest; an item in the middle and the rest; the last two.
recurrence-list-two = { $first } и { $second }
recurrence-list-start = { $first }, { $second }
recurrence-list-middle = { $first }, { $second }
recurrence-list-end = { $first } и { $second }
recurrence-nth-weekday = { $nth ->
        [1] { $weekday } с 1-го по 7-е
        [2] { $weekday } с 8-го по 14-е
        [3] { $weekday } с 15-го по 21-е
        [4] { $weekday } с 22-го по 28-е
        [5] { $weekday } с 29-го
       *[other] { $weekday } в последние 7 дней
    }
recurrence-daily = { $interval ->
        [1] Каждый день
        [one] Каждый { $interval } день
        [few] Каждые { $interval } дня
        [many] Каждые { $interval } дней
       *[other] Каждые { $interval } дня
    }
recurrence-weekly = { $interval ->
        [1] Каждую неделю: { $days }
        [one] Каждую { $interval } неделю: { $days }
        [few] Каждые { $interval } недели: { $days }
        [many] Каждые { $interval } недель: { $days }
       *[other] Каждые { $interval } недели: { $days }
    }
recurrence-monthly-day = { $interval ->
        [1] Каждый месяц, { $day }-го числа
        [one] Каждый { $interval } месяц, { $day }-го числа
        [few] Каждые { $interval } месяца, { $day }-го числа
        [many] Каждые { $interval } месяцев, { $day }-го числа
       *[other] Каждые { $interval } месяца, { $day }-го числа
    }
recurrence-monthly-last-day = { $interval ->
        [1] Каждый месяц в последний день
        [one] Каждый { $interval } месяц в последний день
        [few] Каждые { $interval } месяца в последний день
        [many] Каждые { $interval } месяцев в последний день
       *[other] Каждые { $interval } месяца в последний день
    }
recurrence-monthly-weekday = { $interval ->
        [1] Каждый месяц: { $weekday }
        [one] Каждый { $interval } месяц: { $weekday }
        [few] Каждые { $interval } месяца: { $weekday }
        [many] Каждые { $interval } месяцев: { $weekday }
       *[other] Каждые { $interval } месяца: { $weekday }
    }
recurrence-yearly-day = { $interval ->
        [1] Каждый год { $day } { $month }
        [one] Каждый { $interval } год { $day } { $month }
        [few] Каждые { $interval } года { $day } { $month }
        [many] Каждые { $interval } лет { $day } { $month }
       *[other] Каждые { $interval } года { $day } { $month }
    }
recurrence-yearly-last-day = { $interval ->
        [1] Каждый год в последний день { $month }
        [one] Каждый { $interval } год в последний день { $month }
        [few] Каждые { $interval } года в последний день { $month }
        [many] Каждые { $interval } лет в последний день { $month }
       *[other] Каждые { $interval } года в последний день { $month }
    }
recurrence-yearly-weekday = { $interval ->
        [1] Каждый год: { $weekday } { $month }
        [one] Каждый { $interval } год: { $weekday } { $month }
        [few] Каждые { $interval } года: { $weekday } { $month }
        [many] Каждые { $interval } лет: { $weekday } { $month }
       *[other] Каждые { $interval } года: { $weekday } { $month }
    }
recurrence-after-done-days = { $interval ->
        [one] Через { $interval } день после выполнения
        [few] Через { $interval } дня после выполнения
        [many] Через { $interval } дней после выполнения
       *[other] Через { $interval } дня после выполнения
    }
recurrence-after-done-weeks = { $interval ->
        [one] Через { $interval } неделю после выполнения
        [few] Через { $interval } недели после выполнения
        [many] Через { $interval } недель после выполнения
       *[other] Через { $interval } недели после выполнения
    }
recurrence-after-done-months = { $interval ->
        [one] Через { $interval } месяц после выполнения
        [few] Через { $interval } месяца после выполнения
        [many] Через { $interval } месяцев после выполнения
       *[other] Через { $interval } месяца после выполнения
    }
recurrence-after-done-years = { $interval ->
        [one] Через { $interval } год после выполнения
        [few] Через { $interval } года после выполнения
        [many] Через { $interval } лет после выполнения
       *[other] Через { $interval } года после выполнения
    }
recurrence-with-until = { $rule }, до { $until }
recurrence-with-count = { $count ->
        [1] { $rule }, один раз
        [one] { $rule }, { $count } раз
        [few] { $rule }, { $count } раза
        [many] { $rule }, { $count } раз
       *[other] { $rule }, { $count } раза
    }
weekday-monday = понедельник
weekday-tuesday = вторник
weekday-wednesday = среда
weekday-thursday = четверг
weekday-friday = пятница
weekday-saturday = суббота
weekday-sunday = воскресенье
month-january = января
month-february = февраля
month-march = марта
month-april = апреля
month-may = мая
month-june = июня
month-july = июля
month-august = августа
month-september = сентября
month-october = октября
month-november = ноября
month-december = декабря

## Templates

template-not-found = Шаблона «{ $template }» нет.
template-not-found-hint = Укажите шаблон проекта или шаблон задачи проекта, указанного в `project`, либо используйте ID шаблона из template.list.
template-name-ambiguous = Шаблонов с названием «{ $template }» несколько.
template-name-ambiguous-hint = Укажите `project` или используйте ID шаблона из template.list.
template-built-in = Шаблон «{ $template }» поставляется с Glyphkeel, его нельзя изменить или удалить.
template-built-in-hint = Создайте по нему проект, измените этот проект и сохраните его как собственный шаблон.
template-name-taken = Шаблон «{ $template }» уже есть.
template-name-taken-hint = Выберите другое название или измените этот шаблон.
template-one-source = Укажите ровно что-то одно: `from_task`, `from_project`, `task` или `setup`.
template-kind-mismatch = Шаблон задачи содержит задачу, а шаблон проекта – настройку проекта.
template-needs-project = Шаблон задачи принадлежит проекту: укажите `project`.
template-unreadable = Не удаётся прочитать содержимое шаблона.
template-project-gone = Проекта шаблона «{ $template }» больше нет; укажите `project`.
template-project-needs-name = Шаблон проекта создаёт проект: укажите его `name` и `key`.
template-sprint-active-only = Шаблон может указывать только спринт `active` (спринт, идущий в момент создания задачи по шаблону), а не «{ $sprint }».
template-too-many-tasks = Шаблон создаёт не больше { $max } задач.
template-too-many-pages = Шаблон создаёт не больше { $max } страниц вики.
template-under-later = Подзадача может находиться только под подзадачей, указанной раньше неё.
template-name-twice = «{ $name }» указано дважды.
template-needs-todo-status = Среди статусов должен быть хотя бы один статус «к выполнению» для новых задач.
template-one-default-type = Типом по умолчанию может быть только один тип.
type-due-offset-range = Срок по умолчанию для типа «{ $type }» должен быть от 0 до 3650 дней после создания задачи.
## Status rules and rules for agents

rule-required = { $field ->
        [description] Чтобы задача { $task } перешла в статус «{ $status }», нужно описание.
        [priority] Чтобы задача { $task } перешла в статус «{ $status }», нужен приоритет.
        [start_date] Чтобы задача { $task } перешла в статус «{ $status }», нужна дата начала.
        [due_date] Чтобы задача { $task } перешла в статус «{ $status }», нужен срок.
        [estimate] Чтобы задача { $task } перешла в статус «{ $status }», нужна оценка.
        [labels] Чтобы задача { $task } перешла в статус «{ $status }», нужна хотя бы одна метка.
        [parent] Чтобы задача { $task } перешла в статус «{ $status }», нужна родительская задача.
        [fix_version] Чтобы задача { $task } перешла в статус «{ $status }», нужна версия.
        [custom] Чтобы задача { $task } перешла в статус «{ $status }», нужно значение в поле «{ $name }».
       *[other] Чтобы задача { $task } перешла в статус «{ $status }», нужно значение: { $name }.
    }
rule-required-hint = { $more ->
        [0] Сначала заполните его; правила каждого статуса перечислены в настройках проекта.
        [1] Сначала заполните его и ещё одно обязательное поле; правила каждого статуса перечислены в настройках проекта.
        [one] Сначала заполните его и ещё { $more } обязательное поле; правила каждого статуса перечислены в настройках проекта.
        [few] Сначала заполните его и ещё { $more } обязательных поля; правила каждого статуса перечислены в настройках проекта.
        [many] Сначала заполните его и ещё { $more } обязательных полей; правила каждого статуса перечислены в настройках проекта.
       *[other] Сначала заполните его и ещё { $more } обязательного поля; правила каждого статуса перечислены в настройках проекта.
    }
rule-read-only = { $field ->
        [title] Название задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [description] Описание задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [type] Тип задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [priority] Приоритет задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [start_date] Дату начала задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [due_date] Срок задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [estimate] Оценку задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [progress] Прогресс задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [labels] Метки задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [parent] Родителя задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [fix_version] Версию задачи { $task } нельзя менять, пока она в статусе «{ $status }».
        [custom] Поле «{ $name }» задачи { $task } нельзя менять, пока она в статусе «{ $status }».
       *[other] { $name }: у задачи { $task } это нельзя менять, пока она в статусе «{ $status }».
    }
rule-read-only-hint = Сначала переведите задачу в другой статус или измените правила статуса в настройках проекта.
rule-agents-may-not-enter = Агенты не могут переводить задачи в статус «{ $status }» в проекте { $project }, поэтому задачу { $task } туда перевести нельзя.
rule-agent-field = { $field ->
        [title] Агенты не могут менять название задач в проекте { $project }, поэтому название задачи { $task } не изменено.
        [description] Агенты не могут менять описание задач в проекте { $project }, поэтому описание задачи { $task } не изменено.
        [type] Агенты не могут менять тип задач в проекте { $project }, поэтому тип задачи { $task } не изменён.
        [priority] Агенты не могут менять приоритет задач в проекте { $project }, поэтому приоритет задачи { $task } не изменён.
        [start_date] Агенты не могут менять дату начала задач в проекте { $project }, поэтому дата начала задачи { $task } не изменена.
        [due_date] Агенты не могут менять срок задач в проекте { $project }, поэтому срок задачи { $task } не изменён.
        [estimate] Агенты не могут менять оценку задач в проекте { $project }, поэтому оценка задачи { $task } не изменена.
        [progress] Агенты не могут менять прогресс задач в проекте { $project }, поэтому прогресс задачи { $task } не изменён.
        [labels] Агенты не могут менять метки задач в проекте { $project }, поэтому метки задачи { $task } не изменены.
        [parent] Агенты не могут менять родителя задач в проекте { $project }, поэтому родитель задачи { $task } не изменён.
        [fix_version] Агенты не могут менять версию задач в проекте { $project }, поэтому версия задачи { $task } не изменена.
        [custom] Агенты не могут менять поле «{ $name }» задач в проекте { $project }, поэтому значение у задачи { $task } не изменено.
       *[other] Агенты не могут менять { $name } задач в проекте { $project }.
    }
rule-agent-hint = Это правило для агентов задал человек. Оставьте изменение ему, например напишите в комментарии, что нужно изменить.
rule-field-not-allowed = { $rule ->
        [required] Поле «{ $field }» нельзя сделать обязательным для перехода в статус.
        [read_only] Поле «{ $field }» нельзя сделать доступным только для чтения в статусе.
        [set] Поле «{ $field }» нельзя заполнять при переходе в статус.
        [clear] Поле «{ $field }» нельзя очищать при переходе в статус.
        [agents] Поле «{ $field }» нельзя закрыть от агентов.
       *[other] Поле «{ $field }» нельзя указать в этом правиле.
    }
rule-field-twice = Поле «{ $field }» указано дважды.
rule-too-many-fields = Правило перечисляет не больше { $max } полей.
rule-custom-field-unknown = В { $project } нет настраиваемого поля с ID { $id }.
rule-set-value = { $field ->
        [start_date] Дата начала, задаваемая при переходе в статус, может быть только «today», а не «{ $value }».
        [due_date] Срок, задаваемый при переходе в статус, может быть только «today», а не «{ $value }».
        [progress] Прогресс – целое число от 0 до 100; «{ $value }» им не является.
        [priority] «{ $value }» – не приоритет; ожидается none, low, normal, high или urgent.
       *[other] «{ $value }» здесь задать нельзя.
    }
rule-set-and-cleared = Поле «{ $field }» нельзя одновременно задавать и очищать при переходе в статус.
rule-required-and-cleared = { $field ->
        [custom] Поле «{ $name }» нельзя одновременно требовать и очищать при переходе в статус.
       *[other] Поле «{ $name }» нельзя одновременно требовать и очищать при переходе в статус.
    }
rule-clear-required-field = «{ $name }» – обязательное поле, поэтому статус не может его очищать.

## Automation rules

automation-not-found = Правила автоматизации «{ $rule }» нет.
automation-not-found-hint = Укажите правило по ID или по названию вместе с проектом; список выводит automation.list.
automation-name-ambiguous = Правило автоматизации «{ $rule }» есть в нескольких проектах.
automation-name-ambiguous-hint = Укажите проект правила в `project` или используйте его ID.
automation-name-taken = Правило автоматизации «{ $rule }» здесь уже есть.
automation-name-taken-hint = Выберите другое название или измените это правило.
automation-field-unknown = «{ $field }» – не поле, которое здесь может использовать правило. Укажите название поля или настраиваемое поле в виде `cf:` и его ID.
automation-field-not-used = Этот тип триггера или действия не использует «{ $field }»; не указывайте его.
automation-field-needed = Этому типу триггера или действия нужно «{ $field }».
automation-too-many-fields = Правило указывает не больше { $max } полей.
automation-time = «{ $time }» – не время суток; пишите в виде HH:MM, например 09:30.
automation-text-too-long = Текст длиннее { $max } символов.
automation-link-kind = Связанная задача не может быть подзадачей или родителем; используйте действие, которое создаёт подзадачу.
automation-set-value = Это значение не подходит для «{ $field }».
automation-schedule-needs-condition = Правило по расписанию действует на каждую задачу, подходящую под его условие, поэтому ему нужно условие, например `is:open`.
automation-action-count = В правиле от 1 до { $max } действий.
automation-depth-limit = Правило не выполнено: после одного изменения уже { $max } правил запустили друг друга по цепочке.
automation-rate-limit = Правило не выполнено: за последний час оно уже выполнялось { $max } раз. Позже оно снова будет выполняться.
automation-draft-name = Тестовое правило
automation-off-status-removed = Правило выключено: используемый в нём статус «{ $name }» удалён. Выберите другой статус и снова включите правило.
automation-off-label-removed = Правило выключено: используемая в нём метка «{ $name }» удалена. Выберите другую метку и снова включите правило.
automation-off-type-removed = Правило выключено: используемый в нём тип задачи «{ $name }» удалён. Выберите другой тип и снова включите правило.
automation-off-field-removed = Правило выключено: используемое в нём настраиваемое поле «{ $field }» удалено. Измените правило и снова включите его.
automation-off-option-removed = Правило выключено: в настраиваемом поле «{ $field }» больше нет устанавливаемого правилом варианта «{ $option }». Измените правило и снова включите его.
automation-test-rule-or-draft = Укажите сохранённое правило в `rule` или несохранённое в `draft`, но не оба.

## Dashboards

folder-not-found = Папки «{ $folder }» нет.
folder-not-found-hint = Укажите папку по названию или по ID из folder.list.
folder-name-taken = Папка «{ $folder }» уже есть.
folder-name-taken-hint = Выберите другое название или используйте эту папку.
folder-not-itself = Папку нельзя поставить рядом с ней самой.
folder-with-parent = Подпроект следует за своим родителем, поэтому его нельзя поместить в папку: укажите либо `parent`, либо `folder`.
folder-subproject = { $project } – подпроект; в папки помещаются только проекты верхнего уровня, а подпроекты следуют за родителем.
folder-not-a-neighbour = { $neighbour } – не другой проект той папки, куда помещается { $project }, поэтому { $project } нельзя поставить рядом с ним.
dashboard-not-found = Дашборда «{ $dashboard }» нет.
dashboard-not-found-hint = Укажите дашборд проекта, заданного в `project` (или всего пространства, если проект не указан), либо используйте его ID из dashboard.list.
dashboard-name-taken = Дашборд «{ $dashboard }» здесь уже есть.
dashboard-name-taken-hint = Выберите другое название или измените этот дашборд.
dashboard-widget-not-found = { $count ->
        [0] На дашборде «{ $dashboard }» нет виджетов, поэтому нет и виджета «{ $widget }».
        [1] На дашборде «{ $dashboard }» один виджет, и это не «{ $widget }».
        [one] На дашборде «{ $dashboard }» { $count } виджет, и ни один из них не «{ $widget }».
        [few] На дашборде «{ $dashboard }» { $count } виджета, и ни один из них не «{ $widget }».
        [many] На дашборде «{ $dashboard }» { $count } виджетов, и ни один из них не «{ $widget }».
       *[other] На дашборде «{ $dashboard }» { $count } виджета, и ни один из них не «{ $widget }».
    }
dashboard-widget-not-found-hint = Укажите виджет по ID или по месту в сетке: 1 – первый.
dashboard-setting-unused = Виджет типа «{ $kind }» не принимает параметр «{ $setting }».
dashboard-query-too-long = Запрос виджета – не длиннее { $max } символов.
dashboard-needs-project = Виджету типа «{ $kind }» нужен проект: укажите его или закрепите дашборд за проектом.
dashboard-needs-field = Укажите поле, по которому считать задачи: status, priority, type, label или настраиваемое поле (cf.<name>).
dashboard-field-unknown = Задачи нельзя посчитать по «{ $field }».
dashboard-field-unknown-hint = Используйте status, priority, type, label или настраиваемое поле выбора либо «да/нет» в виде cf.<name>.
dashboard-limit = Виджет выводит от 1 до { $max } строк.
dashboard-days = Виджет охватывает от 1 до { $max } дней.
dashboard-text-too-long = Заметка – не длиннее { $max } символов.
dashboard-width = Ширина виджета – 1, 2 или 3 колонки.
dashboard-too-many-widgets = На дашборде не больше { $max } виджетов.
dashboard-position = Укажите место от 1 до { $max }.
dashboard-project-gone = Проекта виджета ({ $project }) больше нет.
dashboard-project-gone-hint = Выберите для виджета другой проект или удалите виджет.

## Planning reports: velocity, burn-up, estimate accuracy

planning-field-needed = Укажите числовое поле для измерения, например cf.points.
planning-field-unused = Поле указывается только с мерой «field».
# $field is the custom field's name.
planning-field-not-number = Поле «{ $field }» не содержит чисел; выберите поле с целыми или дробными числами.
planning-last = Показывайте от 1 до { $max } спринтов.
workload-weeks = Можно показать от 1 до { $max } недель.
burnup-version-or-sprint = Укажите что-то одно: версию или спринт.
burnup-sprint-not-started = Спринт «{ $sprint }» ещё не начался, поэтому диаграммы выполнения для него нет.

## Mirroring a wiki into a folder of Markdown files

# A revision's note, when the text came from the mirrored file.
wiki-mirror-edited-outside = Изменено вне Glyphkeel, в папке-зеркале
wiki-mirror-none = Вики проекта { $project } не зеркалируется в папку.
wiki-mirror-none-hint = Выберите папку в меню вики или выполните `glyphkeel wiki mirror { $project } --to <folder>`.
wiki-mirror-folder-needed = Укажите папку, в которую зеркалировать вики.
wiki-mirror-folder-bad = «{ $path }» нельзя использовать как папку для вики.
wiki-mirror-folder-unwritable = Не удаётся создать папку «{ $path }»: { $error }
wiki-mirror-folder-workspace = Вики нельзя зеркалировать в собственную папку пространства или в папку, которая её содержит: { $path }
wiki-mirror-folder-gone = Папки-зеркала «{ $path }» нет на месте.
wiki-mirror-folder-gone-hint = Подключите диск, на котором она находится, или выберите папку заново. В вики ничего не изменено.
wiki-mirror-encrypted = Это пространство зашифровано, а файлы зеркала – нет: любой, кто может открыть папку, может прочитать страницы.
wiki-mirror-encrypted-hint = Подтвердите, что страницы можно записывать как обычные файлы (`--plain-files`).
wiki-mirror-unreadable = Не удаётся прочитать папку-зеркало «{ $path }»: { $error }
wiki-mirror-setting-unsaved = Не удалось сохранить папку для вики в ваших личных настройках: { $error }
wiki-mirror-write-failed = Не удаётся записать { $path } в папку-зеркало: { $error }
