# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Preferences: Agents & CLI

preferences-page-agents = Агенты и CLI

agents-cli = Инструмент командной строки
agents-cli-tool = glyphkeel
agents-cli-outside-app = Где находится инструмент, показывает настольное приложение. Настройка ниже использует только имя команды.
agents-cli-flatpak = Glyphkeel работает как Flatpak, поэтому агенты запускают инструмент через Flatpak этой командой.
agents-cli-on-path = Оболочка находит его здесь: { $path }.
agents-cli-on-path-chip = В PATH
agents-cli-not-on-path = Оболочка его не находит. Установка создаст ссылку на копию, поставленную с приложением: { $link }.
agents-cli-not-on-path-dir = Оболочка его не находит. Установка создаст ссылку на копию, поставленную с приложением: { $link }. Этой папки пока нет в PATH, поэтому добавьте её и в настройках оболочки.
agents-cli-bundled-not-on-path = Оболочка его не находит, поэтому в терминале его нельзя запустить по имени. Агенты используют копию, поставленную с приложением: { $path }. Чтобы запускать его из терминала, добавьте эту папку в PATH.
agents-cli-not-on-path-chip = Не в PATH
agents-cli-install = Установить инструмент
agents-cli-installed = Инструмент командной строки установлен.
agents-cli-missing = Его нет в PATH, и с приложением копия не поставлялась. Установите его менеджером пакетов.
agents-cli-missing-chip = Не найден
# On Windows, where the installer puts the tool beside the app and its folder on the PATH.
agents-cli-bundled-not-on-path-windows = В терминале его нельзя запустить по имени: установщику не удалось добавить его папку в PATH. Агенты используют копию, поставленную с приложением: { $path }. Чтобы запускать его из терминала, добавьте эту папку в пользовательскую переменную PATH в переменных среды Windows и откройте новый терминал.
agents-cli-missing-windows = Его нет в PATH, и с приложением копия не поставлялась. Установите Glyphkeel заново, чтобы его вернуть.

agents-clients = Подключить агента
agents-clients-about = Агенты подключаются по MCP и работают с этим пространством, открыто приложение или нет.
agents-client = Клиент
agents-client-run = Выполните в терминале, чтобы добавить Glyphkeel в { $client }:
agents-client-file = Добавьте это в файл настроек { $client } — { $file }:
agents-client-snippet = Настройка для { $client }
agents-project-scope = Только один проект
agents-project-scope-about = Для репозитория: агент видит только этот проект и его подпроекты.
agents-project-file = Поместите это в файл репозитория { $file }:
agents-project-snippet = Настройка только для { $project }
agents-copy = Копировать
agents-copied = Скопировано
agents-copy-failed = Не удалось скопировать текст. Выделите его и скопируйте вручную.

agents-policy = Что могут агенты
agents-max-profile = Наибольшие права агента
agents-profile-read-only = Только чтение
agents-profile-standard = Стандартный
agents-profile-full = Полный
agents-profile-read-only-about = Агенты могут читать, искать и строить отчёты, но ничего не меняют.
agents-profile-standard-about = Агенты могут создавать и менять задачи и перемещать элементы в корзину, но ничего не удаляют насовсем.
agents-profile-full-about = Агенты могут всё, что можете вы, включая очистку корзины и удаление проектов.
agents-ask = Агенты могут спрашивать вас
agents-ask-about = Агент, чей MCP-клиент умеет показать вам вопрос, может попросить разрешения на одно изменение, которое его профиль не допускает или которое удаляет много данных. Выполняется только то, что вы там разрешите, один раз, и в истории отмечается, что вы это подтвердили.
agents-ask-on = Вкл.
agents-ask-off = Выкл.
agents-raise = Расширение прав агентов
agents-raise-about = Расширение прав агентов или их лимитов запрашивает подтверждение в окне на рабочем столе, чтобы агент не мог сам расширить свои права.

agents-files = Файлы, доступные агентам
agents-files-exports = Папка экспорта пространства
agents-files-exports-about = Здесь агенты всегда могут читать и записывать файлы. Простое имя файла, например report.pdf, означает файл в этой папке.
agents-files-add-label = Другие папки
agents-files-add-about = Добавьте папку, файлы из которой агенты могут прикреплять, импортировать или куда могут экспортировать. Папки выбираете вы здесь; агенты добавлять их не могут.
agents-files-outside-app = Папки можно добавить в приложении, где есть выбор папки.
agents-files-add = Добавить папку…
agents-files-remove = Убрать
agents-files-remove-folder = Запретить агентам папку { $folder }
agents-files-rules = Всё остальное
agents-files-rules-about = Агенты не могут указывать другие файлы на этом компьютере, подниматься на папку выше через «..», переходить по ссылкам за пределы этих папок и использовать скрытые файлы. Это касается всех агентов на этом компьютере; ваши собственные команды не ограничены.

agents-limits = Лимиты на сеанс агента
agents-limits-only-here = Кто может их менять
agents-limits-only-here-about = Только вы, здесь, в приложении. Агенты и командная строка не могут менять эти лимиты или отменять ваши изменения.
agents-no-limit = Без лимита
agents-limit-writes = Изменений в минуту
agents-limit-writes-about = Вызовы, которые что-то меняют, за любую минуту. По умолчанию: { $default }.
agents-limit-writes-unit = в минуту
agents-limit-writes-none = Без лимита изменений в минуту
agents-limit-tasks = Новых задач в день
agents-limit-tasks-about = Задачи, которые сеанс создаёт за любые 24 часа. По умолчанию: без лимита.
agents-limit-tasks-unit = в день
agents-limit-tasks-none = Без лимита новых задач в день
agents-limit-trash-call = В корзину за раз
agents-limit-trash-call-about = Со стандартным профилем, за один вызов; подзадачи учитываются. По умолчанию: { $default }.
agents-limit-trash-call-unit = за вызов
agents-limit-trash-call-none = Без лимита элементов в корзину за раз
agents-limit-trash-hour = В корзину за час
agents-limit-trash-hour-about = Со стандартным профилем, за любой час. По умолчанию: { $default }.
agents-limit-trash-hour-unit = в час
agents-limit-trash-hour-none = Без лимита элементов в корзину за час
agents-limit-read-burst = Чтений подряд
agents-limit-read-burst-about = Сколько чтений сеанс может сделать подряд, прежде чем действует лимит ниже. По умолчанию: { $default }. Без лимита: столько, сколько за минуту.
agents-limit-read-burst-unit = подряд
agents-limit-read-burst-none = Без отдельного лимита чтений подряд
agents-limit-reads = Чтений в минуту
agents-limit-reads-about = Инструменты чтения, ресурсы и промпты, в среднем; обновления подписок считаются по одной десятой. Агент только для чтения может читать вдвое больше. По умолчанию: { $default }.
agents-limit-reads-unit = в минуту
agents-limit-reads-none = Без лимита чтений в минуту
agents-limit-read-mb = Данных в минуту
agents-limit-read-mb-about = Замедляет массовое копирование пространства. Агент только для чтения может читать вдвое больше. По умолчанию: { $default } МБ.
agents-limit-read-mb-unit = МБ в минуту
agents-limit-read-mb-none = Без лимита данных в минуту

agents-sessions = Сеансы агентов
agents-sessions-none = Ни один агент ещё не подключался.
agents-sessions-none-about = Каждый раз, когда агент запускает MCP-сервер, здесь появляется сеанс с тем, что он прочитал и изменил.
agents-sessions-more = { $count ->
    [1] Один более старый сеанс не показан.
    [one] { $count } более старый сеанс не показан.
    [few] { $count } более старых сеанса не показаны.
    [many] { $count } более старых сеансов не показаны.
   *[other] { $count } более старого сеанса не показаны.
}
agents-session-name-version = { $name } { $version }
agents-session-running = Подключён
agents-session-since = С { $started }, последняя активность { $seen }
agents-session-ran = С { $started } по { $ended }
agents-session-counts = { $reads ->
    [1] Одно чтение
    [one] { $reads } чтение
    [few] { $reads } чтения
    [many] { $reads } чтений
   *[other] { $reads } чтения
}, { $writes ->
    [1] одно изменение
    [one] { $writes } изменение
    [few] { $writes } изменения
    [many] { $writes } изменений
   *[other] { $writes } изменения
}
agents-session-limited = { $count ->
    [1] Одно чтение отклонено лимитами чтения
    [one] { $count } чтение отклонено лимитами чтения
    [few] { $count } чтения отклонены лимитами чтения
    [many] { $count } чтений отклонены лимитами чтения
   *[other] { $count } чтения отклонены лимитами чтения
}
agents-revert = Откатить сеанс…
agents-revert-nothing = В этом сеансе нечего откатывать.
agents-revert-confirm = { $count ->
    [1] Откатить одно изменение, сделанное { $name } в этом сеансе?
    [one] Откатить { $count } изменение, сделанное { $name } в этом сеансе?
    [few] Откатить { $count } изменения, сделанные { $name } в этом сеансе?
    [many] Откатить { $count } изменений, сделанных { $name } в этом сеансе?
   *[other] Откатить { $count } изменения, сделанные { $name } в этом сеансе?
} Изменения, внесённые с тех пор в те же элементы, сохранятся.
agents-revert-confirm-button = { $count ->
    [1] Откатить одно изменение
    [one] Откатить { $count } изменение
    [few] Откатить { $count } изменения
    [many] Откатить { $count } изменений
   *[other] Откатить { $count } изменения
}
agents-reverted = { $skipped ->
    [0] { $reverted ->
        [1] Одно изменение откачено
        [one] { $reverted } изменение откачено
        [few] { $reverted } изменения откачены
        [many] { $reverted } изменений откачено
       *[other] { $reverted } изменения откачено
    }
   *[other] { $reverted ->
        [1] Одно изменение откачено
        [one] { $reverted } изменение откачено
        [few] { $reverted } изменения откачены
        [many] { $reverted } изменений откачено
       *[other] { $reverted } изменения откачено
    }; { $skipped ->
        [1] одно оставлено как есть
        [one] { $skipped } оставлено как есть
        [few] { $skipped } оставлены как есть
        [many] { $skipped } оставлено как есть
       *[other] { $skipped } оставлено как есть
    }
}

## The local HTTP endpoint

agents-http = Локальная точка HTTP
agents-http-serve = Обслуживать агентов по HTTP
agents-http-serve-about = Для MCP-клиентов, которые подключаются по адресу, а не запускают программу. Пока приложение работает, оно слушает только на этом компьютере (127.0.0.1) и впускает только клиентов, отправивших токен. Включение запрашивает подтверждение в окне на рабочем столе.
agents-http-outside-app = Обслуживать агентов по HTTP может только приложение. Здесь показана настройка, но ничего не слушает.
agents-http-on = Вкл.
agents-http-off = Выкл.
agents-http-port = Порт
agents-http-port-about = Порт на 127.0.0.1, от 1024 до 65535, или любой свободный при каждом запуске приложения.
agents-http-any-port = Любой свободный
agents-http-url = Адрес
agents-http-url-about = Клиенты подключаются сюда. Добавьте /read-only или /full для этого профиля; наибольшие права агента всё равно действуют.
agents-http-copy-url = Копировать адрес
agents-http-token = Токен
agents-http-token-about = Клиенты отправляют его как «Authorization: Bearer» и затем токен. Храните его в секрете; новый токен отключает всех клиентов со старым.
agents-http-token-hidden = ••••••••••••••••
agents-http-token-show = Показать токен
agents-http-token-hide = Скрыть токен
agents-http-copy-token = Копировать токен
agents-http-regenerate = Новый токен
agents-http-client = Настройка для клиента, подключаемого по HTTP:
agents-http-snippet = Настройка HTTP
