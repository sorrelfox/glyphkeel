# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The MCP server's own messages, in Russian. Agents read them as they are;
# errors carry the message's ID and arguments so the app can show its own
# translation. Tool names, field names and the labels of an error's details
# are machine text and stay English. One message per line; placeables are
# { $name }.

## Tools

mcp-no-such-tool = Инструмента «{ $tool }» нет.
mcp-no-such-tool-hint = Используйте один из перечисленных инструментов.
mcp-tool-not-allowed = Ваш профиль ({ $profile }) не разрешает { $tool }: этот инструмент вносит изменения уровня { $safety }.
mcp-tool-not-allowed-hint = Попросите человека разрешить больше в «Настройки › Агенты» или запустить сервер с более высоким --profile.
mcp-rate-limit = { $max ->
        [1] За последнюю минуту этот сеанс сделал одно изменение – больше нельзя.
        [one] За последнюю минуту этот сеанс сделал { $max } изменение – больше нельзя.
        [few] За последнюю минуту этот сеанс сделал { $max } изменения – больше нельзя.
        [many] За последнюю минуту этот сеанс сделал { $max } изменений – больше нельзя.
       *[other] За последнюю минуту этот сеанс сделал { $max } изменения – больше нельзя.
    }
mcp-rate-limit-hint = { $seconds ->
        [1] Подождите одну секунду до следующего изменения.
        [one] Подождите { $seconds } с до следующего изменения.
        [few] Подождите { $seconds } с до следующего изменения.
        [many] Подождите { $seconds } с до следующего изменения.
       *[other] Подождите { $seconds } с до следующего изменения.
    }
mcp-read-limit-calls = { $per_minute ->
        [1] Этот сеанс читал быстрее своего лимита: { $burst } сразу, затем одно чтение в минуту.
        [one] Этот сеанс читал быстрее своего лимита: { $burst } сразу, затем { $per_minute } чтение в минуту.
        [few] Этот сеанс читал быстрее своего лимита: { $burst } сразу, затем { $per_minute } чтения в минуту.
        [many] Этот сеанс читал быстрее своего лимита: { $burst } сразу, затем { $per_minute } чтений в минуту.
       *[other] Этот сеанс читал быстрее своего лимита: { $burst } сразу, затем { $per_minute } чтения в минуту.
    }
mcp-read-limit-bytes = Этот сеанс прочитал больше своего лимита в { $mb } МБ в минуту.
mcp-read-limit-hint = { $seconds ->
        [1] Подождите одну секунду и читайте снова; читайте меньше или меньшими порциями, например с более узким запросом или меньшим limit.
        [one] Подождите { $seconds } с и читайте снова; читайте меньше или меньшими порциями, например с более узким запросом или меньшим limit.
        [few] Подождите { $seconds } с и читайте снова; читайте меньше или меньшими порциями, например с более узким запросом или меньшим limit.
        [many] Подождите { $seconds } с и читайте снова; читайте меньше или меньшими порциями, например с более узким запросом или меньшим limit.
       *[other] Подождите { $seconds } с и читайте снова; читайте меньше или меньшими порциями, например с более узким запросом или меньшим limit.
    }

## Starting the server

mcp-no-data-folder = Папка данных не найдена: HOME не задана.
mcp-no-data-folder-hint = Задайте HOME или XDG_DATA_HOME либо передайте --workspace с путём.
mcp-unknown-toolset = неизвестный набор инструментов «{ $toolset }»; используйте { $toolsets }
mcp-unknown-log-level = неизвестный уровень журнала «{ $level }»; используйте off, error, warn, info, debug или trace

## Prompts

mcp-no-such-prompt = Промпта «{ $prompt }» нет.
mcp-no-such-prompt-hint = Используйте один из перечисленных промптов.
mcp-prompt-not-allowed = Ваш профиль ({ $profile }) не разрешает промпт { $prompt }, или его инструменты отключены: он использует инструменты, которых нет в вашем списке.
mcp-prompt-not-allowed-hint = Попросите человека разрешить больше в «Настройки › Агенты» или запустить сервер с более высоким --profile или с большим набором --toolsets.
mcp-prompt-missing-argument = Промпту { $prompt } нужен аргумент «{ $argument }».
mcp-prompt-unknown-argument = У промпта { $prompt } нет аргумента «{ $argument }».

## Confirmations: the person sees these in the agent's client

mcp-confirm-beyond-profile = { $agent } хочет использовать «{ $title }», который вносит изменения уровня { $safety }, не разрешённые его профилем ({ $profile }). Разрешить один раз?
mcp-confirm-delete-project = { $tasks ->
        [0] { $agent } хочет навсегда удалить проект { $project }. Разрешить?
        [1] { $agent } хочет навсегда удалить проект { $project } с одной задачей. Разрешить?
        [one] { $agent } хочет навсегда удалить проект { $project } с { $tasks } задачей. Разрешить?
        [few] { $agent } хочет навсегда удалить проект { $project } с { $tasks } задачами. Разрешить?
        [many] { $agent } хочет навсегда удалить проект { $project } с { $tasks } задачами. Разрешить?
       *[other] { $agent } хочет навсегда удалить проект { $project } с { $tasks } задачами. Разрешить?
    }
mcp-confirm-purge-trash = { $count ->
        [1] { $agent } хочет навсегда удалить один элемент из корзины. Разрешить?
        [one] { $agent } хочет навсегда удалить { $count } элемент из корзины. Разрешить?
        [few] { $agent } хочет навсегда удалить { $count } элемента из корзины. Разрешить?
        [many] { $agent } хочет навсегда удалить { $count } элементов из корзины. Разрешить?
       *[other] { $agent } хочет навсегда удалить { $count } элемента из корзины. Разрешить?
    }
mcp-confirm-delete-tasks = { $count ->
        [1] { $agent } хочет переместить одну задачу в корзину. Разрешить?
        [one] { $agent } хочет переместить { $count } задачу с подзадачами в корзину. Разрешить?
        [few] { $agent } хочет переместить { $count } задачи с подзадачами в корзину. Разрешить?
        [many] { $agent } хочет переместить { $count } задач с подзадачами в корзину. Разрешить?
       *[other] { $agent } хочет переместить { $count } задачи с подзадачами в корзину. Разрешить?
    }
mcp-confirm-declined = Человек не разрешил { $tool }.
mcp-confirm-declined-hint = Не спрашивайте снова о том же изменении, пока человек сам не скажет.
mcp-confirm-stale = Ответ на вопрос о { $tool } не относится к этому вызову или пришёл слишком поздно.
mcp-confirm-stale-hint = Вызовите инструмент снова без состояния запроса, чтобы спросить ещё раз.

## Resources

mcp-no-such-resource = Ресурса «{ $uri }» нет.
mcp-no-such-resource-hint = Используйте glyphkeel://tasks/KEY, glyphkeel://projects/KEY или glyphkeel://queries?query=QUERY.
mcp-too-many-subscriptions = { $max ->
        [1] Этот сеанс отслеживает один ресурс – больше нельзя.
        [one] Этот сеанс отслеживает { $max } ресурс – больше нельзя.
        [few] Этот сеанс отслеживает { $max } ресурса – больше нельзя.
        [many] Этот сеанс отслеживает { $max } ресурсов – больше нельзя.
       *[other] Этот сеанс отслеживает { $max } ресурса – больше нельзя.
    }

## The HTTP endpoint

mcp-http-no-token = Конечной точке HTTP нужен токен.
mcp-http-port-taken = Порт { $port } занят другой программой.
mcp-http-failed = Не удалось запустить конечную точку HTTP на порту { $port }: { $error }
mcp-http-listening = MCP доступен по адресу { $url }
mcp-http-token-created = Создан токен для конечной точки HTTP, он сохранён в { $file }.
mcp-http-token-where = Клиенты отправляют токен из { $file } (agent_http.token) как "Authorization: Bearer <token>". Нажмите Ctrl+C, чтобы остановить.
mcp-http-no-settings-file = Нет файла личных настроек: HOME не задана.
