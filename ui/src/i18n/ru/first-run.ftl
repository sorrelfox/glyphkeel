# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## First run: the set-up offered when the workspace was just made

first-run-title = Настройка Glyphkeel
first-run-step = Шаг { $step } из { $steps }
first-run-skip = Пропустить настройку
first-run-back = Назад
first-run-next = Далее
first-run-finish = Начать работу

first-run-welcome = Добро пожаловать в Glyphkeel
first-run-workspace = Ваши задачи хранятся на этом компьютере, в пространстве { $name }. Никуда ничего не отправляется.
first-run-workspace-shared = Командная строка и агенты работают с тем же пространством. Его резервные копии – в разделе Настройки › Данные и резервные копии.

first-run-look = Выберите оформление
first-run-look-later = Акцентные цвета и другое – в разделе Настройки › Оформление.

first-run-project = Создайте проект
first-run-project-about = Проект содержит задачи на доске и в списке. Дайте первому проекту имя или пропустите этот шаг.
first-run-project-exists = { $count ->
    [1] В пространстве уже есть один проект. Добавьте ещё один или продолжайте.
    [one] В пространстве уже есть { $count } проект. Добавьте ещё один или продолжайте.
    [few] В пространстве уже есть { $count } проекта. Добавьте ещё один или продолжайте.
    [many] В пространстве уже есть { $count } проектов. Добавьте ещё один или продолжайте.
   *[other] В пространстве уже есть { $count } проекта. Добавьте ещё один или продолжайте.
}
first-run-project-placeholder = Имя проекта
first-run-project-optional = Его ключ, который стоит перед номерами задач, берётся из имени; его можно изменить в настройках проекта.

first-run-agents = Работа с агентами
first-run-agents-about = Агенты, такие как Claude Code, Codex или Cursor, могут читать и менять ваши задачи через MCP в заданных вами пределах.
first-run-agents-later = Настройка каждого клиента – в разделе Настройки › Агенты и CLI.
first-run-agents-open = Настроить агентов
