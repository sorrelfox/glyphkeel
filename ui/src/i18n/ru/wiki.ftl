# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

# The wiki: the page tree, a page with its outline and links, its editor
# and history, wiki windows, and what links to a task.

## The page tree

wiki-pages = Страницы
wiki-new-page = Новая страница
wiki-no-pages = Страниц пока нет.
wiki-page-count =
    { $count ->
        [one] { $count } страница
        [few] { $count } страницы
        [many] { $count } страниц
       *[other] { $count } страницы
    }
wiki-page-menu = Меню страницы
wiki-open = Открыть
wiki-open-window = Открыть в отдельном окне
wiki-open-in-wiki = Открыть в вики
wiki-new-child = Новая вложенная страница
wiki-rename = Переименовать
wiki-delete = В корзину
wiki-brief-set = Сделать вводной для агентов
wiki-brief-unset = Больше не вводная для агентов
wiki-brief-set-done = Теперь агенты получают эту страницу как вводную проекта.
wiki-brief-unset-done = Эта страница больше не служит вводной для агентов.
wiki-home = Главная страница
wiki-home-set = Сделать главной страницей
wiki-home-unset = Больше не главная страница
wiki-home-set-done = Теперь вики открывается на этой странице.
wiki-home-unset-done = Вики снова открывается на первой странице.
# A page marked as a template is offered when a new page is made.
wiki-template = Шаблон
wiki-template-set = Сделать шаблоном
wiki-template-unset = Больше не шаблон
wiki-template-set-done = Теперь новые страницы можно начинать с этой.
wiki-template-unset-done = Эта страница больше не предлагается как шаблон.
# The field of the new-page dialog that picks a template.
wiki-template-field = Основа
wiki-template-blank = Пустая страница
wiki-export = Экспорт…
wiki-import = Импорт папки файлов Markdown…
wiki-import-into = Импорт папки в эту страницу…
# The name the save dialog suggests for a whole wiki's export, without ".zip".
wiki-export-file = { $project }-вики
wiki-exported =
    { $count ->
        [1] Страница экспортирована в Markdown
        [one] { $count } страница экспортирована в Markdown
        [few] { $count } страницы экспортированы в Markdown
        [many] { $count } страниц экспортировано в Markdown
       *[other] { $count } страницы экспортировано в Markdown
    }
wiki-exported-html =
    { $count ->
        [1] Страница экспортирована как веб-страница
        [one] { $count } страница экспортирована как веб-страница
        [few] { $count } страницы экспортированы как веб-страницы
        [many] { $count } страниц экспортировано как веб-страницы
       *[other] { $count } страницы экспортировано как веб-страницы
    }
wiki-deleted = Страница перемещена в корзину
wiki-move-up = Переместить вверх
wiki-move-down = Переместить вниз
wiki-move-in = Вложить в страницу выше
wiki-move-out = Вынести из родительской
wiki-drag = Перетащить { $page }
wiki-expand = Показать вложенные страницы { $page }
wiki-collapse = Скрыть вложенные страницы { $page }
wiki-agent-brief = Вводная для агентов
wiki-empty-text = В этом проекте пока нет страниц вики.
wiki-empty-off = В этом проекте нет страниц вики, и вики выключена.
wiki-files-drop-here = Отпустите, чтобы прикрепить к { $page }

## A page

wiki-page-label = Страница вики { $page }
wiki-window-title = { $page } · { $project }
wiki-breadcrumbs = Место в вики
wiki-changed = Изменено { $time }
wiki-history = История
wiki-revisions = Версии
wiki-edit = Изменить
wiki-read-only-note = В этом проекте вики выключена: страницы можно читать, но не менять. Включите её в параметрах проекта.
wiki-draft-kept = Несохранённые изменения этой страницы сохранились с прошлого раза.
wiki-draft-note = Несохранённый текст хранится на этом устройстве до сохранения · Ctrl+Enter – сохранить · Esc – отменить
wiki-discard = Отменить
wiki-save-message = Заметка об изменении
wiki-save-message-hint = Что изменилось (необязательно)
wiki-merged = Сохранено и объединено с изменением, сделанным за это время.
wiki-conflict-saved = Ваша правка столкнулась с другим изменением.
wiki-conflict-detail = Она сохранена как конфликтная копия; разрешите конфликт вверху страницы.
wiki-conflict =
    { $count ->
        [1] Правка этой страницы столкнулась с другим изменением и сохранена как конфликтная копия.
        [one] { $count } правка этой страницы столкнулась с другими изменениями и сохранена как конфликтная копия.
        [few] { $count } правки этой страницы столкнулись с другими изменениями и сохранены как конфликтные копии.
        [many] { $count } правок этой страницы столкнулись с другими изменениями и сохранены как конфликтные копии.
       *[other] { $count } правки этой страницы столкнулись с другими изменениями и сохранены как конфликтные копии.
    }
wiki-restore = Восстановить эту версию
wiki-restored = Версия восстановлена как новейшая версия страницы.
wiki-missing-page = Страницы «{ $page }» пока нет.

## The aside

wiki-aside = Об этой странице
wiki-outline = На этой странице
wiki-copy-heading-link = Копировать ссылку на { $heading }
wiki-heading-link-copied = Ссылка на заголовок скопирована
wiki-linked-from = Ссылаются сюда
wiki-no-backlinks = Сюда не ссылается ни одна страница.
wiki-references = Ссылки на странице
wiki-missing = Нет страницы
wiki-link-heading = { $page } › { $heading }

## New page and rename

wiki-title = Название
wiki-create = Создать
wiki-new-child-title = Новая страница в { $parent }
wiki-new-in = Она будет вложена в { $parent }.
wiki-new-at-top = Она будет на верхнем уровне дерева.
wiki-rename-title = Переименовать { $page }
wiki-rename-note = Ссылки со старым названием по-прежнему находят страницу.

## What links to a task (the task panel)

backlinks-title = Ссылаются сюда
backlinks-none = Сюда не ссылаются ни страницы, ни задачи, ни комментарии.
backlinks-kind-page = Страница вики
backlinks-kind-task = Описание
backlinks-kind-comment = Комментарий

## Export and folder import

wiki-export-title = Экспорт { $page }
wiki-export-scope = Что экспортировать
wiki-export-scope-page = Эту страницу
wiki-export-scope-subpages = С вложенными страницами
wiki-export-scope-wiki = Всю вики
wiki-export-format = Экспортировать как
wiki-export-format-markdown = Файлы Markdown
wiki-export-format-html = Веб-страницы
wiki-export-markdown-about = Файлы Markdown, удобные для чтения в других редакторах, вместе с прикреплёнными файлами. Ссылки между экспортированными страницами становятся относительными.
wiki-export-html-about = Веб-страницы, которые открываются в любом браузере без приложения, вместе с прикреплёнными файлами и списком страниц. Ссылки между экспортированными страницами продолжают работать.
wiki-export-encrypt-about = Зашифрованный экспорт – это один файл .zip, который открывается только с парольной фразой этого пространства, командой «glyphkeel decrypt-export». Отключите шифрование для файлов, которые читают другие программы.
wiki-export-plain-about = Экспорт сохраняется без шифрования. Страницы увидит любой, кто может прочитать файл.
wiki-import-title = Импорт папки файлов Markdown
wiki-import-into-title = Импорт папки в { $page }
wiki-import-about = Каждый файл Markdown становится страницей, а каждая вложенная папка – страницей, содержащей страницы её файлов. Ссылки между файлами становятся ссылками вики, а изображения и файлы, на которые они ссылаются, прикрепляются к своим страницам. Существующие страницы не меняются.
wiki-import-choose = Выбрать папку…
# In a browser without the app: a folder in the workspace's exports folder.
wiki-import-name = Папка в папке экспорта
wiki-import-checking = Проверка папки…
wiki-importing = Импорт…
wiki-import-summary = Что создаст импорт
wiki-import-makes =
    { $pages ->
        [1] Одна страница
        [one] { $pages } страница
        [few] { $pages } страницы
        [many] { $pages } страниц
       *[other] { $pages } страницы
    } { $files ->
        [0] и ни одного прикреплённого файла.
        [1] и один прикреплённый файл.
        [one] и { $files } прикреплённый файл.
        [few] и { $files } прикреплённых файла.
        [many] и { $files } прикреплённых файлов.
       *[other] и { $files } прикреплённого файла.
    }
wiki-import-start =
    { $count ->
        [1] Импортировать одну страницу
        [one] Импортировать { $count } страницу
        [few] Импортировать { $count } страницы
        [many] Импортировать { $count } страниц
       *[other] Импортировать { $count } страницы
    }
wiki-import-renamed =
    { $count ->
        [1] Одно название уже занято, поэтому к странице добавлен номер:
        [one] { $count } название уже занято, поэтому к страницам добавлен номер:
        [few] { $count } названия уже заняты, поэтому к страницам добавлен номер:
        [many] { $count } названий уже заняты, поэтому к страницам добавлен номер:
       *[other] { $count } названия уже заняты, поэтому к страницам добавлен номер:
    }
wiki-import-renamed-one = { $path } → { $title }
wiki-import-skipped =
    { $count ->
        [1] Один файл пропущен: это не Markdown, и ни одна страница на него не ссылается.
        [one] { $count } файл пропущен: это не Markdown, и ни одна страница на него не ссылается.
        [few] { $count } файла пропущены: это не Markdown, и ни одна страница на них не ссылается.
        [many] { $count } файлов пропущено: это не Markdown, и ни одна страница на них не ссылается.
       *[other] { $count } файла пропущено: это не Markdown, и ни одна страница на них не ссылается.
    }
wiki-imported =
    { $count ->
        [1] Импортирована одна страница
        [one] Импортирована { $count } страница
        [few] Импортированы { $count } страницы
        [many] Импортировано { $count } страниц
       *[other] Импортировано { $count } страницы
    }

## Related tasks (the page's aside)

wiki-related = Связанные задачи
wiki-related-link-here = Ссылаются сюда
wiki-related-mentioned = Упомянуты на странице
wiki-related-from-macros = Из списков задач
wiki-related-none-link-here = Сюда не ссылается ни одна задача.
wiki-related-none-mentioned = На этой странице не упомянуто задач.
wiki-related-none-from-macros = Списки задач на этой странице не находят открытых задач.
# How many tasks a group of related tasks shows.
wiki-related-count = { NUMBER($count) }
wiki-related-closed =
    { $count ->
        [1] Показать закрытую задачу
        [one] Показать { $count } закрытую задачу
        [few] Показать { $count } закрытые задачи
        [many] Показать { $count } закрытых задач
       *[other] Показать { $count } закрытой задачи
    }
wiki-related-closed-shown = Показать закрытые задачи
wiki-related-due = Срок { $date }

## Templates

wiki-templates = Шаблоны
wiki-templates-count =
    { $count ->
        [1] Шаблон
        [one] Шаблоны ({ $count })
        [few] Шаблоны ({ $count })
        [many] Шаблоны ({ $count })
       *[other] Шаблоны ({ $count })
    }
# A template that comes with the program, in the new-page dialog's list.
wiki-template-built-in = { $title } (встроенный)
wiki-template-preview = Просмотр
wiki-template-placeholders = Подстановки вроде {"{{"}date{"}}"} и {"{{"}title{"}}"} заполняются при создании страницы.

## Mirroring the wiki into a folder of Markdown files

wiki-mirror-open = Хранить вики в папке…
wiki-mirror-waits =
    { $count ->
        [1] Зеркальная папка требует внимания: ждёт одна страница
        [one] Зеркальная папка требует внимания: ждёт { $count } страница
        [few] Зеркальная папка требует внимания: ждут { $count } страницы
        [many] Зеркальная папка требует внимания: ждут { $count } страниц
       *[other] Зеркальная папка требует внимания: ждут { $count } страницы
    }
wiki-mirror-title = Хранить вики в папке
wiki-mirror-about = Каждая страница записывается файлом Markdown с названием и ID вверху, вложенные страницы – в папку с тем же именем, а прикреплённые файлы – в папку «files». Ссылки между страницами становятся относительными. Glyphkeel никогда не делает коммитов: используйте для этого свои инструменты.
wiki-mirror-state = Зеркальная папка
wiki-mirror-folder = Папка
wiki-mirror-never = Пока не записана.
wiki-mirror-last =
    { $count ->
        [1] Синхронизировано { $time }, один файл.
        [one] Синхронизировано { $time }, { $count } файл.
        [few] Синхронизировано { $time }, { $count } файла.
        [many] Синхронизировано { $time }, { $count } файлов.
       *[other] Синхронизировано { $time }, { $count } файла.
    }
wiki-mirror-two-way = Переносить правки файлов обратно в вики
wiki-mirror-two-way-about = Изменённый файл становится новой версией своей страницы; если страница тоже изменилась, текст файла сохраняется как конфликтная копия. Удалённый файл перемещает свою страницу в корзину только после вашего подтверждения.
wiki-mirror-plain-files = Всё равно записывать страницы простыми файлами
wiki-mirror-choose = Выбрать папку…
wiki-mirror-choose-other = Выбрать другую папку…
wiki-mirror-apply = Сохранить
wiki-mirror-sync = Синхронизировать сейчас
wiki-mirror-stop = Перестать хранить вики в папке
wiki-mirror-stopped = Вики больше не записывается в папку; её файлы остаются там.
wiki-mirror-close = Закрыть
wiki-mirror-synced =
    { $written ->
        [0] Папка синхронизирована.
        [1] Записан один файл.
        [one] Записан { $written } файл.
        [few] Записано { $written } файла.
        [many] Записано { $written } файлов.
       *[other] Записано { $written } файла.
    } { $imported ->
        [0] {""}
        [1] Одна страница пришла из папки.
        [one] { $imported } страница пришла из папки.
        [few] { $imported } страницы пришли из папки.
        [many] { $imported } страниц пришло из папки.
       *[other] { $imported } страницы пришло из папки.
    }
wiki-mirror-blocked =
    { $count ->
        [1] Один файл в папке записан не Glyphkeel, поэтому его не тронули.
        [one] { $count } файл в папке записан не Glyphkeel, поэтому его не тронули.
        [few] { $count } файла в папке записаны не Glyphkeel, поэтому их не тронули.
        [many] { $count } файлов в папке записаны не Glyphkeel, поэтому их не тронули.
       *[other] { $count } файла в папке записаны не Glyphkeel, поэтому их не тронули.
    }
wiki-mirror-conflicts-title = Конфликты
wiki-mirror-conflicts =
    { $count ->
        [1] Изменились и файл этой страницы, и сама страница. Разрешите конфликтную копию на странице; после этого её файл будет записан заново:
        [one] У { $count } страницы изменились и файл, и сама страница. Разрешите конфликтные копии на страницах; после этого их файлы будут записаны заново:
        [few] У этих { $count } страниц изменились и файлы, и сами страницы. Разрешите конфликтные копии на страницах; после этого их файлы будут записаны заново:
        [many] У этих { $count } страниц изменились и файлы, и сами страницы. Разрешите конфликтные копии на страницах; после этого их файлы будут записаны заново:
       *[other] У этих { $count } страниц изменились и файлы, и сами страницы. Разрешите конфликтные копии на страницах; после этого их файлы будут записаны заново:
    }
wiki-mirror-missing-title = Файлы, удалённые в папке
wiki-mirror-missing =
    { $count ->
        [1] Файл этой страницы удалён в папке:
        [one] Файл { $count } страницы удалён в папке:
        [few] Файлы этих { $count } страниц удалены в папке:
        [many] Файлы этих { $count } страниц удалены в папке:
       *[other] Файлы этих { $count } страниц удалены в папке:
    }
wiki-mirror-trash-missing =
    { $count ->
        [1] Переместить страницу в корзину
        [one] Переместить { $count } страницу в корзину
        [few] Переместить { $count } страницы в корзину
        [many] Переместить { $count } страниц в корзину
       *[other] Переместить { $count } страницы в корзину
    }
wiki-mirror-restore-missing = Оставить страницы и записать их файлы заново
