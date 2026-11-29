# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Working with git: the repositories linked to a project, the commits that
# name a task, and links to a repository's web pages. Forge names
# (Forgejo, Gitea, GitLab, GitHub) are product names and stay as they are.

project-settings-git = Git

## Project settings › Git

git-repositories = Репозитории
git-repositories-about = Git-репозитории на этом компьютере: коммиты, в сообщениях которых указан ключ задачи, показываются в этой задаче. Они читаются через git здесь, ничего не загружается и не отправляется. Папка каждого репозитория – настройка этого компьютера: на другом компьютере выберите её заново.
git-repositories-none = Репозиториев пока нет.
git-add-repository = Добавить репозиторий…
git-repository-path = Папка репозитория
git-change-folder = Сменить папку…
git-choose-folder = Выбрать папку…
git-folder-not-here = Нет папки на этом компьютере
git-remove-repository = Отвязать { $name }
git-repository-removed = Репозиторий отвязан, прочитанные из него коммиты забыты.
git-not-scanned = Ещё не прочитан.
git-scanned =
    { $count ->
        [1] Прочитан { $time }: один коммит указывает задачи.
        [one] Прочитан { $time }: { $count } коммит указывает задачи.
        [few] Прочитан { $time }: { $count } коммита указывают задачи.
        [many] Прочитан { $time }: { $count } коммитов указывают задачи.
       *[other] Прочитан { $time }: { $count } коммита указывают задачи.
    }
git-scan-failed = Последнее чтение не удалось: { $error }
git-scan-now = Прочитать сейчас
git-missing-toast = Не удаётся прочитать коммиты: git не установлен.
git-missing-toast-detail = Установите git, затем нажмите «Прочитать сейчас» в настройках Git проекта.
git-web-kind = Веб-сайт
git-web-address = Веб-адрес репозитория
# A hint in the empty field: what the address looks like.
git-web-address-placeholder = Адрес на хостинге, с владельцем и репозиторием
git-web-suggested = Удалённый репозиторий origin подсказывает { $base }.
git-web-use-suggested = Использовать
git-host-none = Нет
git-host-forgejo = Forgejo
git-host-gitea = Gitea
git-host-gitlab = GitLab
git-host-github = GitHub
git-branch-template = Имена веток
git-branch-template-help = Шаблон веток задач, которые создаёт glyphkeel start и копирует «Копировать имя ветки»: {"{"}key{"}"} (ключ задачи) и любые из {"{"}type{"}"}, {"{"}slug{"}"} (название), {"{"}project{"}"} и {"{"}number{"}"}. Если пусто: {"{"}type{"}"}/{"{"}key{"}"}-{"{"}slug{"}"}.
# The title of an imagined task, for the example of a branch name.
git-template-example-title = Форма входа
git-branch-template-example = Например: { $branch }
git-template-changed = Шаблон имён веток изменён.

## The task panel: commits that name the task

git-commits-title = Коммиты
git-commits-list = Коммиты, указывающие задачу
git-branches-list = Ветки задачи
git-commits-none = Ни один коммит пока не указывает эту задачу.
git-commit-by = { $author }, { $time }
git-copy-hash = Копировать хеш { $hash }
git-hash-copied = Скопировано: { $hash }.
git-open-commit = Коммит
git-open-branch = Ветка
git-compare = Сравнить
git-pull = PR #{ $number }
git-copy-link-of = Копировать ссылку: { $what }
git-link-copied = Ссылка скопирована.
git-copy-failed = Не удалось скопировать в буфер обмена.
git-branch-not-yet = ещё не создана
git-open-folder = Открыть папку { $name }

## The task menu

git-copy-branch = Копировать имя ветки
git-branch-copied = Скопировано: { $branch }.
git-open-branch-in = Открыть ветку в { $host }

## Activity

activity-entity-repository = Репозиторий
activity-entity-git_settings = Настройка Git
