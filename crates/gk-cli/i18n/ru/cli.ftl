# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The command line's own text, in Russian: its help, the labels of its
# output and its errors. The operations' summaries and their options' help
# come from the operation catalog; the engine's messages are in the
# engine's file. One message per line; placeables are { $name }.

## Help

cli-about = Glyphkeel, локальный менеджер задач, в командной строке.
cli-long-about = Без команды запускает приложение (с `--quick-add` – только его окно быстрого добавления). Любая другая команда выполняет одну операцию в рабочем пространстве, в том числе пока приложение открыто.
cli-exit-codes = Коды выхода: 0 – успех, 1 – ошибка использования или неверный ввод, 2 – не найдено, 3 – изменение отклонено, 4 – проблема с рабочим пространством или хранилищем.
cli-quick-add-help = Открыть окно быстрого добавления задачи; приложение запускается, если оно не запущено (команда для ярлыка на рабочем столе)
cli-workspace-help = Рабочее пространство: имя в папке данных или путь к папке [по умолчанию: последнее открытое, иначе Personal]
cli-json-help = Вывести результат операции в формате JSON
cli-quiet-help = Ничего не выводить при успехе; ошибки по-прежнему идут в стандартный поток ошибок
cli-no-color-help = Без цвета в справке и сообщениях (также при заданной NO_COLOR)
cli-tz-help = Часовой пояс для «сегодня» и местного времени в этой команде: "system" или имя IANA, например Europe/Berlin [по умолчанию: из личных настроек]
cli-open-about = Запустить приложение, при желании – на задачах или других ссылках
cli-open-links-help = Ключ задачи (`TM-41`) или ссылка `glyphkeel://`
# The placeholder for the links in the usage line, in capitals.
cli-open-links-value = ССЫЛКА
cli-mcp-about = Предоставить рабочее пространство ИИ-агенту по MCP (стандартный ввод и вывод или локальный HTTP с --http)
cli-mcp-long-about = Предоставляет рабочее пространство ИИ-агенту по MCP через стандартный ввод и вывод, а с --http – на 127.0.0.1 для клиентов, которые подключаются по адресу. Аргументы – это аргументы MCP-сервера; их перечисляет `glyphkeel mcp --help`.
cli-completions-about = Вывести скрипт автодополнения для оболочки
cli-man-about = Вывести man-страницу (roff)
cli-group-about = Команды: { $commands }
cli-input-help = Весь ввод в формате JSON или `-`, чтобы прочитать его из стандартного ввода; заданные параметры имеют приоритет
cli-yes-help = Подтвердить заранее: это нельзя отменить
cli-lang-help = Язык справки, сообщений и вывода для людей, в виде тега, например de или pt-BR [по умолчанию: GLYPHKEEL_LANG, иначе язык, выбранный в приложении, иначе язык системы]
cli-completions-shell-help = Оболочка, для которой написать скрипт
cli-help-about = Вывести справку программы или указанной команды
cli-help-commands-help = Слова команды, например `task show`
# The placeholder for those words in the usage line, in capitals.
cli-help-commands-value = КОМАНДА
# An option's help followed by the words it takes.
cli-help-with-values = { $help } [возможные значения: { $values }]
# The help's headings, with their punctuation, and the help of the options
# every command has.
cli-help-usage = Использование:
cli-help-commands = Команды:
cli-help-arguments = Аргументы:
cli-help-options = Параметры:
# The words standing for options and for a command in usage lines
# (`glyphkeel task [OPTIONS] <COMMAND>`); keep the brackets.
cli-usage-options = [ПАРАМЕТРЫ]
cli-usage-command = <КОМАНДА>
cli-usage-command-optional = [КОМАНДА]
# Added to the help of an option that takes several values.
cli-help-many = { $help } (повторите параметр или разделите значения запятыми; запятую внутри значения пишите как \,)
cli-help-help = Вывести справку (подробнее – с --help)
cli-version-help = Вывести версию

## Values of options

cli-expected-bool = ожидается `true` или `false`
cli-expected-integer = ожидается целое число
cli-expected-number = ожидается число
cli-expected-json = ожидается JSON: { $error }

## Mistakes on the command line

cli-usage-unknown-argument = неожиданный аргумент «{ $arg }»
cli-usage-unknown-command = неизвестная команда «{ $command }»
cli-usage-missing-command = «{ $command }» требует одну из своих команд
cli-usage-missing-arguments = не хватает: { $args }
cli-usage-conflict = «{ $arg }» нельзя использовать вместе с «{ $other }»
cli-usage-repeated = «{ $arg }» можно указать только один раз
cli-usage-no-value = «{ $arg }» требует значения
cli-usage-invalid-value = недопустимое значение «{ $value }» для «{ $arg }»
cli-usage-invalid-value-why = недопустимое значение «{ $value }» для «{ $arg }»: { $reason }
cli-usage-invalid-value-choices = недопустимое значение «{ $value }» для «{ $arg }»; возможные значения: { $values }
cli-usage-no-equals = «{ $arg }» требует значения после знака равенства («{ $arg }=…»)
cli-usage-value-count = «{ $arg }» принимает { $count ->
    [1] одно значение
    [one] { $count } значение
    [few] { $count } значения
    [many] { $count } значений
   *[other] { $count } значения
  }, а не { $given }
cli-usage-wrong-values = «{ $arg }» получил неверное число значений
cli-usage-invalid-utf8 = аргумент не является корректным текстом UTF-8
cli-usage-output-failed = не удалось вывести справку: { $error }
cli-usage-output-failed-plain = не удалось вывести справку
# Any other mistake on the command line.
cli-usage-other = командная строка недопустима
# A correction clap suggests: a command, an option or a value.
cli-usage-did-you-mean = может быть, «{ $suggestion }»?
cli-usage-line = Использование: { $usage }
cli-usage-more = Подробнее – добавьте --help.
cli-help-unknown = Команды «{ $command }» нет.

## Output

cli-error = glyphkeel: { $message }
cli-hint = подсказка: { $hint }
# One field's change in a table cell: its name, the value before and the value after.
cli-field-change = { $field }: { $before } → { $after }
# A value that wasn't set, in a field's change.
cli-no-value = –
cli-choices = варианты: { $choices }
cli-field = поле: { $field }
cli-shown-of-total = { $shown } из { $total }
cli-next-page = следующая страница: --cursor { $cursor }
cli-none = (нет)
cli-true = да
cli-false = нет
cli-confirm = { $summary }
    Это нельзя отменить. Продолжить? [y/N]
# The answers that confirm, separated by spaces.
cli-confirm-yes = y yes д да

## Errors

cli-quick-add-alone = --quick-add открывает окно быстрого добавления и не принимает команду.
cli-quick-add-alone-hint = Запустите `glyphkeel --quick-add` отдельно.
cli-man-failed = Не удалось записать man-страницу: { $error }.
cli-output-failed = Не удалось записать вывод: { $error }.
cli-input-unreadable = Не удалось прочитать ввод: { $error }.
cli-input-not-object = Ввод должен быть объектом JSON.
cli-input-not-json = Ввод – некорректный JSON: { $error }.
cli-no-home = Не удалось найти домашнюю папку, поэтому папки данных по умолчанию нет.
cli-no-home-hint = Укажите папку рабочего пространства с помощью --workspace <путь>.
cli-workspace-name = «{ $name }» не может быть именем рабочего пространства: используйте буквы, цифры, пробелы, «-» или «_», не более 64 символов.
cli-workspace-name-hint = Имя состоит из букв, цифр, пробелов, «-» и «_»; чтобы указать папку, задайте путь, например ./my-workspace.
cli-workspace-missing = По пути { $path } нет рабочего пространства.
cli-workspace-missing-hint = Проверьте имя или путь, заданные в --workspace.
cli-workspace-list-about = Перечислить рабочие пространства в папке данных; то, в котором работают команды, отмечено
cli-workspace-create-about = Создать новое пустое рабочее пространство в папке данных
cli-workspace-create-name-help = Его имя: буквы, цифры, пробелы, «-» и «_»
cli-workspace-rename-about = Переименовать рабочее пространство в папке данных; оно не должно быть открыто
cli-workspace-rename-old-help = Текущее имя рабочего пространства
cli-workspace-rename-new-help = Его новое имя
cli-workspace-open-about = Отныне работать в этом рабочем пространстве: его используют команды, агенты и приложение при следующем запуске
cli-workspace-open-name-help = Имя в папке данных или путь к папке
cli-workspace-list-current = { $name } (команды работают в нём)
cli-workspace-list-other = { $name }
cli-workspace-list-none = В папке данных пока нет рабочих пространств.
cli-workspace-created = Создано рабочее пространство «{ $name }».
cli-workspace-renamed = Рабочее пространство «{ $old }» переименовано в «{ $new }».
cli-workspace-opened = Теперь команды и агенты работают в «{ $name }»; приложение откроет его при следующем запуске.
cli-workspace-encrypt-about = Зашифровать рабочее пространство парольной фразой или сменить её; оно не должно быть открыто
cli-workspace-encrypt-long = Шифрует базу данных рабочего пространства парольной фразой или задаёт зашифрованной базе новую парольную фразу. Рабочее пространство не должно быть открыто: сначала закройте приложение, другие команды и серверы агентов. Перед этим создаётся резервная копия, и резервные копии в его папке резервных копий тоже шифруются. Сохранённые файлы (вложения) остаются незашифрованными. В терминале парольная фраза запрашивается дважды, иначе читается одной строкой из стандартного ввода. Без парольной фразы данные восстановить нельзя.
cli-workspace-decrypt-about = Снова хранить рабочее пространство без шифрования; оно не должно быть открыто
cli-workspace-encrypted = Рабочее пространство «{ $name }» зашифровано. Резервная копия, созданная перед этим: { $backup }.
cli-workspace-decrypted = Рабочее пространство «{ $name }» больше не зашифровано. Резервная копия, созданная перед этим: { $backup }.
cli-passphrase-prompt = Парольная фраза для «{ $name }»:
cli-passphrase-wrong = Эта парольная фраза не открывает рабочее пространство.
cli-passphrase-export = Парольная фраза зашифрованного экспорта:
cli-passphrase-new = Новая парольная фраза:
cli-passphrase-repeat = Та же парольная фраза ещё раз:
cli-passphrase-mismatch = Парольные фразы не совпадают.
cli-passphrase-empty = Парольная фраза пуста.
cli-passphrase-empty-hint = Введите парольную фразу или передайте одну строку команде через конвейер.
cli-passphrase-unreadable = Не удалось прочитать парольную фразу: { $error }
cli-passphrase-export-wrong = Эта парольная фраза не открывает экспорт.

# `glyphkeel decrypt-export`
cli-decrypt-export-about = Записать открытое содержимое зашифрованного экспорта
cli-decrypt-export-long = Открывает экспорт, сохранённый зашифрованным рабочим пространством (файл CSV или JSON, диаграмму или архив), с парольной фразой пространства, из которого он взят: из GLYPHKEEL_PASSPHRASE или по запросу в терминале. Открытое содержимое записывается в новый файл: указанный в --output, иначе с именем экспорта без «.encrypted». С --output - или для имени без этого окончания оно выводится в стандартный вывод. Содержимое открытой копии увидит любой, кто может её прочитать.
cli-decrypt-export-file-value = ФАЙЛ
cli-decrypt-export-file-help = Зашифрованный экспорт
cli-decrypt-export-output-value = ПУТЬ
cli-decrypt-export-output-help = Записать открытое содержимое в этот новый файл («-»: стандартный вывод)
cli-decrypt-export-done = Расшифровано в { $path }.
cli-decrypt-export-not-encrypted = { $path } – не зашифрованный экспорт.
cli-decrypt-export-unreadable = Не удалось прочитать { $path }: { $error }
cli-decrypt-export-exists = { $path } уже существует. Выберите новый файл.
cli-decrypt-export-damaged = Зашифрованный экспорт { $path } повреждён или изменён.
cli-decrypt-export-failed = Не удалось записать открытое содержимое: { $error }
cli-decrypt-export-terminal = Открытое содержимое не выводится в терминал.
cli-decrypt-export-terminal-hint = Добавьте --output с новым файлом или направьте вывод в файл или другую программу.
cli-link-invalid = «{ $link }» – не ключ задачи и не ссылка glyphkeel://.
cli-link-invalid-hint = Укажите ключ, например TM-41, или ссылку, например glyphkeel://open/TM-41.
cli-app-missing = Приложения ({ $app }) нет ни рядом с этой программой, ни в PATH.
cli-app-missing-hint = Установите приложение или пользуйтесь командами, которые перечисляет `glyphkeel --help`.
cli-app-start-failed = Не удалось запустить { $app }: { $error }.

## Boards, as `board` prints them

# The board's heading: the project's key.
cli-board-heading = Доска проекта { $project }
# A column's heading: the status and how many tasks it holds.
cli-board-column = { $name } ({ $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    })
cli-board-limit = лимит { $limit }
cli-board-over-limit = превышен лимит { $limit }
cli-board-under-minimum = меньше минимума { $minimum }
cli-board-collapsed = свёрнута
cli-board-no-cards = нет карточек
# A card's coloured edge: what it stands for (a colour rule's name, the type, label or priority).
cli-board-edge = кромка: { $name }
# A card's cover: the image's file name.
cli-board-cover = обложка: { $name }
cli-board-older = { $count ->
        [one] { $count } старая закрытая задача скрыта
        [few] { $count } старые закрытые задачи скрыты
        [many] { $count } старых закрытых задач скрыто
       *[other] { $count } старой закрытой задачи скрыто
    }
cli-board-hidden = { $columns ->
        [one] { $columns } скрытая колонка
        [few] { $columns } скрытые колонки
        [many] { $columns } скрытых колонок
       *[other] { $columns } скрытой колонки
    }, всего { $tasks ->
        [one] { $tasks } задача
        [few] { $tasks } задачи
        [many] { $tasks } задач
       *[other] { $tasks } задачи
    }
# With swimlanes: a lane's heading, its name and how many cards it holds.
cli-board-lane = Дорожка: { $name } ({ $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    })
# The lane of the cards without a value, by what the lanes group by.
cli-board-lane-empty = { $by ->
        [parent] Без родителя
        [priority] Без приоритета
        [label] Без метки
        [sprint] Без спринта
       *[other] Без значения
    }
# A priority's lane.
cli-board-lane-priority = { $priority ->
        [urgent] Срочный
        [high] Высокий
        [normal] Обычный
       *[low] Низкий
    }
# A parent's lane: the parent's key and title.
cli-board-lane-parent = { $key } { $title }
# With swimlanes: the columns first, with their totals and limits.
cli-board-columns = Колонки
# With swimlanes: a column within a lane, and how many of the lane's cards it holds.
cli-board-lane-column = { $name } ({ $count })
# The board across projects, as `board all` prints it.
cli-board-across-heading = Моя работа
# The board across projects narrowed by a query.
cli-board-across-query = Запрос: { $query }
# The board across projects kept to the projects of a folder.
cli-board-across-folder = Папка: { $folder }
# A column of the board across projects: a status category.
cli-board-category = { $category ->
        [todo] К выполнению
        [in_progress] В работе
       *[done] Готово
    }
# A card on the board across projects: its status in its own project.
cli-board-status = [{ $status }]

## Dashboards, as `dashboard show` prints them

cli-dashboard-heading = { $name }
# A dashboard pinned to a project: its name and the project's key.
cli-dashboard-heading-project = { $name } ({ $project })
cli-dashboard-empty = На этом дашборде пока нет виджетов.
# A widget's heading: its place in the grid and its title.
cli-dashboard-widget = { $place }. { $title }
# A widget that can't be shown, with why.
cli-dashboard-error = ! { $message }
cli-dashboard-tasks = { $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }
# A listed task's status and due date.
cli-dashboard-task-due = ({ $status }, срок { $due })
# One bar or line of figures: what it counts and how many.
cli-dashboard-bar = { $name }: { $count }
# The bar of the tasks without a value.
cli-dashboard-no-value = (нет)
cli-dashboard-created-closed = С { $from } по { $to }: создано { $created }, закрыто { $closed }, открыто на конец { $open }
cli-dashboard-cycle-time = Закрыто: { $count }; медиана времени цикла – { $cycle } дн., медиана времени выполнения – { $lead } дн.
cli-dashboard-time-total = С { $from } по { $to }: всего { $total }
cli-dashboard-burndown = { $sprint }: открыто { $open } из { $total } задач
# The burn-up of a version or sprint at its last day.
cli-dashboard-burnup = { $name }: выполнено { $completed } из { $scope }
cli-dashboard-burnup-forecast = При таком темпе: { $date }
# One completed sprint: work it took on and work it completed.
cli-dashboard-velocity-sprint = { $sprint }: взято { $committed }, выполнено { $completed }
cli-dashboard-velocity-average = Среднее за последние { $count }: { $average }
# Tasks compared, the median ratio of spent to estimated time, and the share within 20 percent.
cli-dashboard-estimates = { $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }: медиана { $median }× от оценки, { $share }% в пределах 20%
# A week of the workload: its days, the hours planned in it against its capacity, and its tasks.
cli-dashboard-workload = { $start } – { $end }: запланировано { $planned } ч из { $capacity } ч, { $count ->
        [one] { $count } задача
        [few] { $count } задачи
        [many] { $count } задач
       *[other] { $count } задачи
    }
# A week with more work planned than it can hold.
cli-dashboard-workload-over = Перегрузка: { $over } ч
cli-dashboard-version = { $name }: закрыто { $closed } из { $total } задач ({ $percent }%)
# One change of the activity: when, who, the operation and the item.
cli-dashboard-change = { $at }  { $actor }  { $op }  { $item }
# One failed automation run: when, the rule and why.
cli-dashboard-run = { $at }  { $rule }: { $message }

## The widgets' own titles

cli-widget-query-count = Подходящие задачи
# The title of a widget that counts the open tasks (query is:open), as the starter dashboard has.
cli-widget-open-tasks = Открытые задачи
cli-widget-query-list = Список задач
cli-widget-created-closed = Созданные и закрытые
cli-widget-cumulative-flow = Накопительная диаграмма
cli-widget-cycle-time = Время цикла
cli-widget-time-report = Учтённое время
cli-widget-burndown = Диаграмма сгорания спринта
cli-widget-version-progress = Ход версии
cli-widget-burnup = Диаграмма выполнения
cli-widget-velocity = Скорость спринтов
cli-widget-estimate-accuracy = Точность оценок
cli-widget-workload = Загрузка этой недели
cli-widget-tasks-by-field = Задачи по полю
cli-widget-due-soon = Скоро срок
cli-widget-overdue = Просроченные
cli-widget-activity = Недавняя активность
cli-widget-automation-failures = Сбои автоматизаций
cli-widget-note = Заметка

## Working with git: glyphkeel start, done and stop, and glyphkeel git

cli-start-about = Начать работу над задачей: её ветка, статус и таймер за один шаг
cli-start-long = Создаёт ветку задачи по шаблону имени ветки (или переключается на неё, если она есть), переводит задачу в первый статус «в работе» и запускает на ней таймер. Запускайте внутри репозитория git; ничего не отправляется и не загружается. Шаблон берётся из настройки git glyphkeel.branchTemplate репозитория, иначе из настройки проекта, иначе {"{"}type{"}"}/{"{"}key{"}"}-{"{"}slug{"}"}.
cli-start-task-help = Задача: её ключ, например TM-41
cli-start-status-help = Перевести её в этот статус вместо первого статуса «в работе»
cli-start-no-branch-help = Не создавать ветки и не переключаться
cli-start-no-status-help = Не менять статус
cli-start-no-timer-help = Не запускать таймер
cli-start-stash-help = Перед переключением убрать незакоммиченные изменения в stash git
cli-start-keep-help = Переключиться с незакоммиченными изменениями, которые git переносит, когда может
cli-start-started = Начата работа над { $task }: { $title }
cli-start-status = Статус: { $status }
cli-start-timer = Таймер запущен.
cli-start-branch-created = Создана ветка { $branch }, выполнено переключение на неё.
cli-start-branch-switched = Выполнено переключение на ветку { $branch }.
cli-start-branch-already = Уже на ветке { $branch }.
cli-start-bad-branch = «{ $branch }» – недопустимое имя ветки; измените шаблон имени ветки.
cli-start-stash-message = Перед glyphkeel start { $task }
cli-start-dirty-hint = Сначала закоммитьте их или укажите --stash, чтобы убрать их, или --keep, чтобы взять их с собой.
cli-done-about = Закончить работу над задачей: остановить её таймер и перевести её в статус «готово»
cli-done-task-help = Задача: её ключ; по умолчанию – задача, названная в текущей ветке
cli-done-status-help = Перевести её в этот статус (например, Review) вместо первого статуса «готово»
cli-done-no-status-help = Не менять статус
cli-done-no-timer-help = Не останавливать таймер
cli-done-switch-back-help = Затем вернуться на ветку репозитория по умолчанию
cli-done-keep-help = С --switch-back: переключиться с незакоммиченными изменениями
cli-stop-about = Остановить таймер на задаче; с --status также перевести её
cli-stop-status-help = Также перевести её в этот статус
cli-done-timer-logged = Таймер остановлен, учтено { $duration }.
cli-done-timer-stopped = Таймер остановлен.
cli-done-status = { $task } – в статусе { $status }.
cli-done-switched-back = Выполнен возврат на { $branch }.
cli-done-no-default = Ветка репозитория по умолчанию неизвестна.
cli-done-which-task = Какая задача? Текущая ветка не называет ни одной.
cli-done-which-task-hint = Укажите ключ задачи, например glyphkeel done TM-41.
cli-done-dirty-hint = Сначала закоммитьте их или укажите --keep, чтобы взять их с собой.
cli-git-dirty = В репозитории есть незакоммиченные изменения.
cli-git-no-folder = Не удалось прочитать текущую папку: { $error }
cli-git-missing = Не удалось запустить Git: { $error }
cli-git-missing-hint = Установите git или убедитесь, что программа git есть в PATH.
cli-git-not-a-repository = { $path } находится не внутри репозитория git.
cli-git-not-a-repository-hint = Запустите команду в папке репозитория.
cli-git-failed = Git отказал: { $error }
cli-git-install-about = Добавлять ключ задачи из имени ветки в сообщения коммитов с помощью хука git в этом репозитории
cli-git-install-long = Устанавливает хук prepare-commit-msg в репозитории, в котором выполняется команда. Если имя ветки содержит ключ задачи (feature/TM-41-login), хук добавляет ключ в сообщение коммита как трейлер (Task: TM-41) или, с --prefix, перед темой, если сообщение ещё не упоминает его. Уже имеющийся хук продолжает выполняться первым; с --force он вместо этого откладывается в сторону. Хук никогда не останавливает коммит. glyphkeel git uninstall-hooks снова удаляет его.
cli-git-install-force-help = Отложить уже имеющийся хук вместо того, чтобы выполнять его первым
cli-git-install-scan-help = Также установить хук post-commit, который читает каждый новый коммит в рабочее пространство (glyphkeel git scan)
cli-git-install-prefix-help = Ставить ключ перед темой, а не в трейлер
cli-git-install-trailer-help = Имя трейлера; по умолчанию Task
cli-git-trailer-name = «{ $name }» не может быть именем трейлера: используйте буквы, цифры и дефисы.
cli-git-uninstall-about = Удалить хуки, добавленные glyphkeel git install-hooks, и вернуть те, которые они заменили
cli-git-links-about = Вывести веб-ссылки на коммиты, ветки и пул-реквесты задачи
cli-git-links-task-help = Задача: её ключ, например TM-41
cli-git-hook-about = Работа хука prepare-commit-msg: добавить ключ задачи из ветки в сообщение
cli-git-hook-comment-message =
    Добавлено glyphkeel git install-hooks: вставляет ключ задачи из имени ветки
    в сообщения коммитов. glyphkeel git uninstall-hooks снова удаляет его.
cli-git-hook-comment-scan =
    Добавлено glyphkeel git install-hooks --scan: читает каждый новый коммит в
    рабочее пространство. glyphkeel git uninstall-hooks снова удаляет его.
cli-git-hook-warning = glyphkeel: ключ задачи не добавлен в сообщение коммита.
cli-git-hook-scan-warning = glyphkeel: новый коммит не прочитан в рабочее пространство.
cli-git-hook-aside = Мешает { $path }: хук, отложенный ранее, всё ещё там.
cli-git-hook-aside-hint = Сначала выполните glyphkeel git uninstall-hooks или переместите этот файл.
cli-git-hook-write = Не удалось изменить { $path }: { $error }
cli-git-message-file = Не удалось изменить файл сообщения коммита { $path }: { $error }
cli-git-installed = Установлен хук { $hook }.
cli-git-updated = Хук { $hook } обновлён.
cli-git-chained = Установлен хук { $hook }; прежний хук выполняется первым, из { $path }.
cli-git-replaced = Установлен хук { $hook }; прежний хук сохранён в { $path }.
cli-git-removed = Хук { $hook } удалён.
cli-git-restored = Хук { $hook } удалён, заменённый им хук возвращён.
cli-git-none-installed = Здесь не установлено ни одного хука glyphkeel.
cli-git-link-commit = Коммит { $hash }: { $url }
cli-git-link-branch = Ветка { $branch }: { $url }
cli-git-link-compare = Сравнить { $branch }: { $url }
cli-git-link-pull = PR #{ $number }: { $url }
cli-git-links-none = У { $task } нет веб-ссылок: задайте веб-адрес репозиториев проекта с помощью glyphkeel git repo update.
