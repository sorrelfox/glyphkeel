# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The desktop app's own text, shown by Rust: the native confirmation
# dialogs, the file choosers, the tray menu, the autostart entry, the
# reminders' notifications and the errors of the app's own commands, in
# Russian. The page loads this file too, so that it shows these errors in
# the person's language. One message per line; a plural continues on indented lines;
# placeables are { $name }.

## Confirmations of operations that can't be undone

confirm-title = Это нельзя отменить
confirm-cancel = _Отмена
confirm-continue = _Продолжить
confirm-delete = _Удалить навсегда
confirm-restore = _Восстановить
confirm-purge-all = Очистить всю корзину? Всё, что в ней есть, будет удалено навсегда вместе с текстом в истории.
confirm-purge-items = { $count ->
    [1] Удалить навсегда один элемент из корзины? Его текст тоже будет удалён из истории.
    [one] Удалить навсегда { $count } элемент из корзины? Их текст тоже будет удалён из истории.
    [few] Удалить навсегда { $count } элемента из корзины? Их текст тоже будет удалён из истории.
    [many] Удалить навсегда { $count } элементов из корзины? Их текст тоже будет удалён из истории.
   *[other] Удалить навсегда { $count } элемента из корзины? Их текст тоже будет удалён из истории.
    }
confirm-backup-delete = Удалить навсегда резервную копию «{ $name }»? Сохранённые файлы, которые использовала только она, будут удалены вместе с ней.
confirm-backup-restore = Заменить всё рабочее пространство резервной копией «{ $name }»? Сначала будет создана резервная копия текущего состояния, затем рабочее пространство откроется заново.
confirm-other = { $summary }
confirm-agent-raise-title = Разрешить агентам больше?
confirm-agent-raise = _Разрешить
confirm-agent-raise-standard = Разрешить агентам изменять задачи и перемещать элементы в корзину? Тогда это сможет делать каждый агент, подключённый через MCP, если сам не запросит меньше.
confirm-agent-raise-full = Разрешить агентам всё, включая удаление навсегда? Тогда каждый агент, подключённый через MCP, сможет очищать корзину и удалять проекты, если сам не запросит меньше.
confirm-agent-raise-refused = Агентам разрешено не больше, чем раньше: изменение не подтверждено.
confirm-agent-limits-raise = Повысить лимиты для агентов? Тогда каждый агент, подключённый через MCP, сможет вносить больше изменений, создавать больше задач или перемещать в корзину больше элементов, чем раньше.
confirm-agent-confirmations-on = Разрешить агентам спрашивать у вас разрешение на изменение, которое не разрешает их профиль, или на удаление многого? Каждый раз их MCP-клиент покажет вам вопрос, и выполнится только то, что вы там разрешите.
confirm-agent-approvals-off = Разрешить агентам без вашего одобрения вносить изменения, которые сейчас ждут его? Тогда каждый агент, подключённый через MCP, сможет вносить их сразу, насколько позволяет его профиль.
confirm-agent-http-on = Разрешить агентам подключаться к приложению по локальному HTTP? Тогда любая программа на этом компьютере, у которой есть токен, сможет работать в открытом рабочем пространстве как агент.
confirm-agent-http-refused = Конечная точка HTTP для агентов остаётся выключенной: изменение не подтверждено.
confirm-agent-limits-refused = Лимиты для агентов остаются прежними: изменение не подтверждено.

## Notifications of reminders

notification-open = Открыть
# An agent proposed changes that wait for the person's approval.
notification-proposals = { $count ->
        [1] Изменение ждёт вашего одобрения
        [one] { $count } изменение ждёт вашего одобрения
        [few] { $count } изменения ждут вашего одобрения
        [many] { $count } изменений ждут вашего одобрения
       *[other] { $count } изменения ждут вашего одобрения
    }
notification-proposals-body = { $count ->
        [1] Его предложил { $agent }. Откройте «Одобрения» в Glyphkeel, чтобы его проверить.
        [one] Их предложил { $agent }. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
        [few] Их предложил { $agent }. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
        [many] Их предложил { $agent }. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
       *[other] Их предложил { $agent }. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
    }
notification-proposals-body-agents = { $count ->
        [1] Его предложил агент. Откройте «Одобрения» в Glyphkeel, чтобы его проверить.
        [one] Их предложили агенты. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
        [few] Их предложили агенты. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
        [many] Их предложили агенты. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
       *[other] Их предложили агенты. Откройте «Одобрения» в Glyphkeel, чтобы их проверить.
    }
# An automatic backup failed: the backup folder is missing, full or can't be written.
notification-backup-failed = Автоматическое резервное копирование не удалось
notification-backup-failed-body = Проверьте, что диск папки резервных копий подключён и на нём есть место. Прежние резервные копии сохранены; Glyphkeel попробует снова через час.
# $key is a task key, such as TM-41.
notification-reminder = Напоминание: { $key }
# $day is the due date as the task has it, such as 2026-11-24.
notification-due = Срок { $key } – { $day }
notification-due-soon = Скоро срок { $key }
notification-timer = Таймер на { $key } всё ещё идёт
# A notification an automation rule left about a task; its text is the body.
notification-automation = Автоматизация: { $key }
# A reminder that came due while the app wasn't running. $what is one of the
# notification titles above.
notification-missed = Пропущено: { $what }
# The text under a notification: the task's title, then the reminder's own note.
notification-body-with-note = { $title }
    { $note }
notification-missed-many = { $count ->
    [1] Одно пропущенное напоминание
    [one] { $count } пропущенное напоминание
    [few] { $count } пропущенных напоминания
    [many] { $count } пропущенных напоминаний
   *[other] { $count } пропущенного напоминания
    }
# $keys is a list of task keys; $more is how many more are left out (0 when none).
notification-missed-many-body = { $more ->
    [0] Они наступили, пока Glyphkeel был закрыт: { $keys }
   *[other] Они наступили, пока Glyphkeel был закрыт: { $keys }, …
    }

## The notification of the digest at the start

# Shown once when the app starts, if agents changed something since the
# person last dismissed the digest on Today.
notification-digest = { $sessions ->
    [1] Пока вас не было, агент внёс изменения
    [one] Пока вас не было, { $sessions } агент внёс изменения
    [few] Пока вас не было, { $sessions } агента внесли изменения
    [many] Пока вас не было, { $sessions } агентов внесли изменения
   *[other] Пока вас не было, { $sessions } агента внесли изменения
    }
# $changes counts the items agents changed; the title names the sessions.
notification-digest-body = { $changes ->
    [1] Одно изменение. Какое – видно на экране «Сегодня».
    [one] { $changes } изменение. Какие – видно на экране «Сегодня».
    [few] { $changes } изменения. Какие – видно на экране «Сегодня».
    [many] { $changes } изменений. Какие – видно на экране «Сегодня».
   *[other] { $changes } изменения. Какие – видно на экране «Сегодня».
    }

## The command-line tool

cli-install-nothing = Нечего устанавливать: оболочка уже находит инструмент командной строки, или он не входит в приложение.
cli-install-exists = { $path } уже существует и не является ссылкой на инструмент командной строки этого приложения. Сначала удалите его или продолжайте пользоваться им.
cli-install-failed = Не удалось создать ссылку { $path }: { $reason }

## Preferences › About

# $file is a file name, such as THIRD-PARTY-NOTICES.txt.
legal-text-missing = Файл { $file } не входит в эту копию приложения. Он также есть в исходном коде Glyphkeel.

## File choosers

chooser-cancel = _Отмена
# The page asked for an operation with a file or folder it named itself; only the system's chooser may name one.
page-path-refused = { $op } берёт { $field } из системного окна выбора, а не со страницы.
chooser-attach-title = Прикрепить файлы
chooser-attach = _Прикрепить
chooser-version-title = Загрузить новую версию
chooser-version = _Загрузить
chooser-save-title = Сохранить копию
chooser-save = _Сохранить
chooser-export-title = Экспорт в архив
chooser-export-folder-title = Экспорт в новую папку
chooser-export = _Экспортировать
chooser-import-title = Импорт архива
chooser-import-folder-title = Импорт папки архива
chooser-csv-title = Импорт задач из файла CSV
chooser-holidays-title = Импорт праздников из файла календаря
chooser-tool-title = Импорт экспорта другой программы
chooser-tool-folder-title = Импорт папки заметок Markdown
tool-import-unknown = «{ $op }» – не импорт файла другой программы.
csv-input-not-an-object = Параметры импорта – не объект.
chooser-import = _Выбрать
chooser-zip-filter = Архивы (.zip)
chooser-backup-folder-title = Выберите папку для резервных копий
chooser-backup-folder = _Выбрать
chooser-wiki-folder-title = Импорт папки файлов Markdown в вики
chooser-mirror-folder-title = Выберите папку для хранения страниц вики в виде файлов Markdown
chooser-agent-folder-title = Выберите папку, доступную агентам
chooser-calendar-folder-title = Выберите папку для ленты календаря
calendar-folder-unknown-feed = Ленты календаря «{ $id }» нет.
chooser-repository-title = Выберите папку репозитория git
agent-folders-not-stored = Не удалось сохранить папки, доступные агентам, в { $file }: { $error }.

## The tray icon of background mode

tray-tooltip = Glyphkeel
tray-open = Открыть Glyphkeel
tray-quick-add = Быстро добавить…
tray-quit = Выйти

## The quick-add shortcut, as the desktop's shortcut settings name it

shortcut-description = Быстро добавить задачу

## Starting with the system

autostart-comment = Держит Glyphkeel запущенным в фоне для напоминаний.
autostart-reason = Запускать Glyphkeel при входе в систему, чтобы напоминания приходили вовремя.
autostart-no-home = Нет домашней папки для записи автозапуска.
autostart-failed = Не удалось изменить запись автозапуска { $path }: { $reason }
autostart-portal-failed = Рабочий стол не позволил Glyphkeel запускаться вместе с системой: { $reason }
autostart-run-key-failed = Glyphkeel не удалось изменить своё место среди приложений, запускаемых при входе в систему: { $reason }

## Errors of the app's own commands. $error is the system's own words.

preference-bad-name = «{ $name }» – не имя настройки.
preference-too-large = Настройка «{ $name }» слишком велика.
preferences-too-many = Слишком много настроек.
time-zone-not-stored = Не удалось сохранить часовой пояс в { $file }: { $error }.
workspace-closed = Рабочее пространство закрыто.
workspace-closed-quitting-hint = Приложение завершает работу.
workspace-no-data-folder = Не удалось найти папку данных.
workspace-no-data-folder-hint = Задайте XDG_DATA_HOME или HOME.
workspace-no-data-folder-env-hint = Задайте XDG_DATA_HOME или HOME либо укажите папку в GLYPHKEEL_WORKSPACE.
operation-stopped = Операция неожиданно прервалась: { $error }.
command-stopped = Команда неожиданно прервалась: { $error }.
app-quitting = Приложение завершает работу.
file-details-unreadable = Не удалось прочитать сведения о файле: { $error }.
file-version-unknown = У файла нет версии { $version }.
file-content-missing = Сохранённое содержимое { $name } отсутствует.
file-content-missing-hint = Восстановите рабочее пространство из резервной копии.
file-thumbnail-unreadable = Не удалось прочитать миниатюру: { $error }.
file-attach-owner = Укажите задачу или страницу вики, к которой прикрепить файлы.
file-path-not-text = Путь к { $name } не читается как текст.
file-drop-unknown = Эти перетащенные файлы больше неизвестны.
file-drop-unknown-hint = Перетащите их снова.
file-runs-programs = { $name } может запускать программы, поэтому не открывается.
file-runs-programs-hint = Сохраните его и сначала просмотрите.
file-copy-failed = Не удалось скопировать { $name }, чтобы открыть: { $error }.
file-save-failed = Не удалось сохранить { $name } туда: { $error }.
file-open-name-failed = Не удалось дать файлу имя для открытия: { $error }.
file-open-failed = Не удалось открыть файл: { $error }.
file-no-app = Ни одно приложение не открыло файл: { $error }.
file-no-app-hint = Сохраните его и откройте сами.
file-open-unsupported = На этой платформе файлы пока нельзя открывать.
export-too-large = Экспорт слишком велик для сохранения.
pdf-save-failed = Не удалось записать файл PDF: { $error }
export-unreadable = Не удалось прочитать экспорт.
chooser-failed = Не удалось показать окно выбора файлов: { $error }.
chooser-unsupported = На этой платформе файлы пока нельзя выбирать.
archive-unknown = Выбранный архив больше неизвестен.
archive-unknown-hint = Выберите архив снова.
link-too-long = Адрес слишком длинный, чтобы его открыть.
link-not-an-address = Это не адрес: { $error }.
link-not-external = Вне приложения открываются только веб-адреса (http, https) и адреса почты.
repository-unknown = Этот репозиторий больше не связан с проектом.
repository-folder-missing = Не удалось открыть папку { $path }.
link-open-failed = Не удалось открыть ссылку: { $error }.
link-no-program = Ни одна программа не открыла ссылку: { $error }.
link-unsupported = На этой платформе ссылки пока нельзя открывать.
links-main-window-only = Ссылки открывает только главное окно.
quick-add-hide-only = Скрыть себя может только окно быстрого добавления.
quick-add-listen-only = Здесь слушает только окно быстрого добавления.
task-window-bad-key = { $key } – не ключ задачи.
task-window-failed = Не удалось открыть окно задачи: { $error }.
wiki-window-bad-id = { $id } – не ID страницы.
wiki-window-failed = Не удалось открыть окно вики: { $error }.
shortcut-not-a-choice = «{ $keys }» – не одно из доступных сочетаний клавиш.

## The agents' HTTP endpoint

agent-http-no-settings-file = Не удалось сохранить параметры конечной точки HTTP: нет домашней папки для личных настроек.
agent-http-not-stored = Не удалось сохранить параметры конечной точки HTTP в { $file }: { $error }
agent-http-port-range = Порт { $port } использовать нельзя: выберите от 1024 до 65535 или позвольте приложению выбрать свободный.

## The app lock and the workspace's encryption

app-locked = Glyphkeel заблокирован.
lock-notice-title = Напоминание Glyphkeel
lock-notice-body = Наступило напоминание. Разблокируйте Glyphkeel, чтобы его увидеть.
lock-notice-proposals-title = Одобрение Glyphkeel
lock-notice-proposals-body = Изменение ждёт вашего одобрения. Разблокируйте Glyphkeel, чтобы его увидеть.
lock-passphrase-empty = Введите парольную фразу.
lock-passphrase-wrong = Парольная фраза неверна.
lock-not-possible = Нет парольной фразы для разблокировки.
lock-not-possible-hint = Зашифруйте рабочее пространство или задайте парольную фразу для блокировки в «Настройки», «Безопасность».
