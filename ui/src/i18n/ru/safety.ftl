# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# History and data safety: the activity feed, the trash, backups, export
# and import, and moving things to the trash.

## Screens and actions

view-trash = Корзина
view-activity = Активность
action-trash = Корзина
action-activity = Активность
preferences-page-data = Данные и резервные копии

## Moving to the trash

trash-move = { $count ->
    [1] Переместить в корзину
    [one] Переместить { $count } задачу в корзину
    [few] Переместить { $count } задачи в корзину
    [many] Переместить { $count } задач в корзину
   *[other] Переместить { $count } задачи в корзину
}
trash-tasks-moved = { $count ->
    [1] { $total ->
        [1] Задача перемещена в корзину
        [one] Задача и её подзадачи перемещены в корзину (всего { $total })
        [few] Задача и её подзадачи перемещены в корзину (всего { $total })
        [many] Задача и её подзадачи перемещены в корзину (всего { $total })
       *[other] Задача и её подзадачи перемещены в корзину (всего { $total })
    }
    [one] { $count } задача перемещена в корзину
    [few] { $count } задачи перемещены в корзину
    [many] { $count } задач перемещено в корзину
   *[other] { $count } задачи перемещено в корзину
}
history-task-trashed = Перемещена в корзину
history-task-restored = Восстановлена из корзины

## The trash

trash-toolbar = Действия с корзиной
trash-filter-kind = Вид объекта
trash-filter-project = Проект
trash-kind-all = Всё
trash-kind-task = Задача
trash-kind-project = Проект
trash-kind-wiki_page = Страница вики
trash-kind-comment = Комментарий
trash-kind-file = Файл
trash-kind-file_version = Прежняя версия файла
trash-file-version = Версия { $number }
trash-kind-time_entry = Запись времени
trash-restore = Восстановить
trash-purge = Удалить навсегда
trash-empty = Очистить корзину
trash-about = { $days ->
    [1] Объекты хранятся в корзине один день, затем удаляются навсегда.
    [one] Объекты хранятся в корзине { $days } день, затем удаляются навсегда.
    [few] Объекты хранятся в корзине { $days } дня, затем удаляются навсегда.
    [many] Объекты хранятся в корзине { $days } дней, затем удаляются навсегда.
   *[other] Объекты хранятся в корзине { $days } дня, затем удаляются навсегда.
}
trash-none = Корзина пуста.
trash-more = Показать ещё
trash-select-all = Выбрать всё показанное
trash-select = Выбрать { $title }
trash-untitled = (без названия)
trash-on-task = в задаче { $key }
trash-contains = { $count ->
    [1] и ещё один объект
    [one] и ещё { $count } объект
    [few] и ещё { $count } объекта
    [many] и ещё { $count } объектов
   *[other] и ещё { $count } объекта
}
trash-column-item = Объект
trash-column-kind = Вид
trash-column-project = Проект
trash-column-deleted = Удалено
trash-column-purged = Удаление
trash-deleted-by = { $actor } · { $time }
trash-days-left = { $days ->
    [0] сегодня
    [1] через один день
    [one] через { $days } день
    [few] через { $days } дня
    [many] через { $days } дней
   *[other] через { $days } дня
}
trash-restored = { $total ->
    [1] Восстановлен один объект
    [one] Восстановлен { $total } объект
    [few] Восстановлено { $total } объекта
    [many] Восстановлено { $total } объектов
   *[other] Восстановлено { $total } объекта
}
trash-purged = { $total ->
    [1] Один объект удалён навсегда
    [one] { $total } объект удалён навсегда
    [few] { $total } объекта удалено навсегда
    [many] { $total } объектов удалено навсегда
   *[other] { $total } объекта удалено навсегда
}

## The activity feed

activity-filters = Фильтры
activity-filter-project = Проект
activity-filter-actor = Кто
activity-actor-all = Все
activity-actor-user = Люди
activity-actor-agent = Агенты
activity-from = С
activity-to = По
activity-clear-filters = Сбросить фильтры
activity-count = { $shown } из { $total }
activity-none = Изменений пока нет.
activity-none-matching = Нет изменений, подходящих под фильтры.
activity-loading = Загрузка более ранних изменений…
activity-column-when = Когда
activity-column-who = Кто
activity-column-what = Что
activity-column-project = Проект
activity-column-revert = Откат
# A task the change belongs to, as it is now: "TM-41: Fix the login".
activity-task = { $key }: { $title }
activity-created = Создано: { $entity }
activity-changed = Изменено: { $entity }
activity-trashed = В корзине: { $entity }
activity-restored = Восстановлено: { $entity }
activity-purged = Удалено навсегда: { $entity }
activity-entity-task = Задача
activity-entity-project = Проект
activity-entity-comment = Комментарий
activity-entity-attachment = Файл
activity-entity-time_entry = Запись времени
activity-entity-work_kind = Тип работы
activity-entity-relation = Связь
activity-entity-status = Статус
activity-entity-task_type = Тип задачи
activity-entity-label = Метка
activity-entity-layout = Макет доски
activity-entity-list_layout = Макет списка
activity-entity-gantt_layout = Макет диаграммы Ганта
activity-entity-view = Представление
activity-entity-wiki_page = Страница вики
activity-entity-settings = Параметры
activity-entity-timer = Таймер
activity-entity-description = Описание
activity-entity-series = Серия повторений
activity-entity-template = Шаблон
activity-entity-other = Объект

## Search inside files

file-index-title = Поиск внутри файлов
file-index-about = Поиск читает текст внутри прикреплённых текстовых файлов, PDF и файлов Office – в фоне и без сторонних программ. Отсканированные PDF находятся только по имени.
file-index-progress = Прочитано файлов
file-index-read = { $read } из { $files }
file-index-waiting = { $count ->
    [one] { $count } файл ждёт чтения
    [few] { $count } файла ждут чтения
    [many] { $count } файлов ждут чтения
   *[other] { $count } файла ждут чтения
  }
file-index-done = Все файлы прочитаны
file-index-with-text = С текстом
file-index-skipped = Текст не найден
file-index-skipped-about = Отсканированы, зашифрованы, повреждены или слишком велики для безопасного чтения; находятся только по имени.
file-index-again = Прочитать заново
file-index-again-about = Заново читает в фоне все прикреплённые файлы. Пока каждый файл не прочитан, поиск находит то же, что и раньше.
file-index-again-started = Прикреплённые файлы читаются заново.

## Backups

backups-title = Резервные копии
backups-about = Резервная копия – это проверенная копия базы данных и сохранённых файлов. Приложение создаёт их по расписанию ниже и хранит последние.
backups-folder = Папка резервных копий
backups-folder-about = Куда отныне сохраняются резервные копии. Созданные раньше остаются на месте.
backups-folder-change = Изменить…
backups-folder-default = По умолчанию
backups-folder-changed = Теперь резервные копии сохраняются в новую папку.
backups-folder-old-stay = Созданные раньше резервные копии остаются в старой папке.
backups-last = Последняя копия
backups-never = Пока нет
backups-now-about = Создать резервную копию пространства сейчас.
backups-making = Создание копии…
backups-list = Хранимые копии
backups-column-made = Создана
backups-column-kind = Вид
backups-column-size = Размер
backups-column-check = Проверка
backups-column-actions = Действия
backups-files = { $count ->
    [1] один сохранённый файл
    [one] { $count } сохранённый файл
    [few] { $count } сохранённых файла
    [many] { $count } сохранённых файлов
   *[other] { $count } сохранённого файла
}
backups-unchecked = Не проверена
backups-checking = Проверка…
backups-check-ok = { $count ->
    [1] В порядке; проверен один файл
    [one] В порядке; проверен { $count } файл
    [few] В порядке; проверено { $count } файла
    [many] В порядке; проверено { $count } файлов
   *[other] В порядке; проверено { $count } файла
}
backups-check-problems = { $count ->
    [1] Одна проблема
    [one] { $count } проблема
    [few] { $count } проблемы
    [many] { $count } проблем
   *[other] { $count } проблемы
}
backups-verify = Проверить
backups-restore = Восстановить…
backups-delete = Удалить…
backup-kind-daily = Ежедневная
backup-kind-weekly = Еженедельная
backup-kind-monthly = Ежемесячная
backup-kind-manual = Вручную
backup-kind-pre_migration = Перед обновлением
backup-kind-safety = Страховочная
backup-kind-pre_restore = Перед восстановлением
backup-made = Резервная копия создана: { $name }

## Automatic backups

backups-auto-title = Автоматические копии
backups-auto-about = Автоматические резервные копии сохраняются в папку резервных копий, пока приложение открыто. Если в назначенное время приложение было закрыто, копия создаётся при следующем запуске. Их может запускать и таймер: glyphkeel backup run --scheduled.
backups-auto-frequency = Расписание
backups-auto-frequency-off = Выкл.
backups-auto-frequency-daily = Ежедневно
backups-auto-frequency-weekly = Еженедельно
backups-auto-weekday = День
backups-auto-at-time = В заданное время
backups-auto-at-time-about = Местное время суток.
backups-auto-any-time-about = Выкл.: когда с последней копии прошёл день (или неделя).
backups-auto-time = Время суток
backups-auto-keep-daily = Ежедневные копии
backups-auto-keep-weekly = Еженедельные копии
backups-auto-keep-weekly-about = Первая устаревшая ежедневная копия каждой недели остаётся как еженедельная.
backups-auto-keep-monthly = Ежемесячные копии
backups-auto-keep-monthly-about = Первая устаревшая еженедельная копия каждого месяца остаётся как ежемесячная.
backups-auto-unit = { $count ->
        [one] копия
        [few] копии
        [many] копий
       *[other] копии
    }
backups-auto-last = Последняя автоматическая копия
backups-auto-last-ok = { $at }, { $size }
backups-auto-last-missed = { $at }, { $size } (пропущена, создана при следующем запуске)
backups-auto-last-failed = Сбой { $at }: { $error }
backups-auto-next = Следующая автоматическая копия
backups-auto-next-off = Нет: расписание выключено
backups-auto-run = Запустить сейчас
backups-auto-run-about = Создать автоматическую копию сейчас – в папку резервных копий, с хранением по правилам выше.
backup-deleted = Резервная копия удалена: { $name }
backup-restored = Пространство восстановлено из { $name }
backup-restored-previous = Прежнее состояние сохранено как резервная копия { $name }.

## Export and import

transfer-title = Экспорт и импорт
transfer-export-about = Записать проекты или всё рабочее пространство в архив файлов JSON и Markdown вместе с вложениями.
transfer-import-about = Добавить проекты из архива в это пространство. Всё, что уже здесь есть, не изменится.
transfer-export-title = Экспорт
transfer-export-scope = Что экспортировать
transfer-scope-all = Всё рабочее пространство
transfer-scope-some = Выбранные проекты
transfer-export-projects = Проекты для экспорта
transfer-export-subprojects = Каждый проект экспортируется со своими подпроектами.
transfer-format-label = Формат
transfer-format-zip = Один файл .zip
transfer-format-folder = Папка
transfer-export-choose = Выбрать место…
transfer-export-start = Экспортировать
transfer-export-browser = Архив сохраняется в папку экспорта пространства.
transfer-encrypt = Зашифровать экспорт
transfer-encrypt-about = Зашифрованный экспорт – это один файл .zip. Он открывается только в Glyphkeel, с парольной фразой этого пространства.
transfer-exported-encrypted = Экспорт зашифрован парольной фразой этого пространства.
transfer-import-encrypted = { $name } – зашифрованный экспорт. Введите парольную фразу пространства, из которого он сделан.
# Saving an export the window makes (a list or report as CSV or JSON, a chart as a picture) in an encrypted workspace.
export-file-title = Сохранить экспорт
export-file-encrypt-about = Зашифрованный файл открывается только в Glyphkeel, с парольной фразой этого пространства: в окне импорта или командой «glyphkeel decrypt-export».
export-file-plain-about = Файл сохраняется без шифрования. Его содержимое увидит любой, кто может его прочитать.
export-file-download = Скачать
export-file-encrypt-browser = Зашифровать экспорт может только настольное приложение. Выключите «Зашифровать экспорт», чтобы скачать его без шифрования.
transfer-import-passphrase = Парольная фраза
transfer-import-passphrase-wrong = Эта парольная фраза не открывает экспорт.
transfer-import-open = Открыть
# The archive's file name: a .zip file, or a folder without an extension.
transfer-export-name = { $format ->
    [zip] glyphkeel-export-{ $date }.zip
   *[folder] glyphkeel-export-{ $date }
}
transfer-exporting = Экспорт…
transfer-exported = { $count ->
    [1] Экспортирован один проект
    [one] Экспортирован { $count } проект
    [few] Экспортировано { $count } проекта
    [many] Экспортировано { $count } проектов
   *[other] Экспортировано { $count } проекта
}
transfer-done = Готово
transfer-count-projects = Проекты
transfer-count-tasks = Задачи
transfer-count-comments = Комментарии
transfer-count-attachments = Файлы
transfer-count-wiki_pages = Страницы вики
transfer-count-time_entries = Записи времени
transfer-import-title = Импорт
transfer-import-choose-about = Выберите архив: файл .zip или папку, экспортированные этой программой. Архив полностью проверяется до импорта.
transfer-import-zip = Выбрать файл .zip…
transfer-import-folder = Выбрать папку…
transfer-import-name = Архив в папке экспорта
transfer-import-check = Проверить
transfer-checking = Проверка архива…
transfer-importing = Импорт…
transfer-check-ok = { $name } можно импортировать. Он записан версией { $version }.
transfer-taken-title = Занятые ключи проектов
transfer-taken-about = { $count ->
    [1] Один ключ проекта здесь уже занят. Задайте проекту новый ключ:
    [one] { $count } ключ проекта здесь уже занят. Задайте каждому проекту новый ключ:
    [few] { $count } ключа проектов здесь уже заняты. Задайте каждому проекту новый ключ:
    [many] { $count } ключей проектов здесь уже заняты. Задайте каждому проекту новый ключ:
   *[other] { $count } ключа проектов здесь уже заняты. Задайте каждому проекту новый ключ:
}
transfer-new-key = Новый ключ для { $key }
transfer-import-start = { $count ->
    [1] Импортировать один проект
    [one] Импортировать { $count } проект
    [few] Импортировать { $count } проекта
    [many] Импортировать { $count } проектов
   *[other] Импортировать { $count } проекта
}
transfer-imported = { $count ->
    [1] Импортирован один проект
    [one] Импортирован { $count } проект
    [few] Импортировано { $count } проекта
    [many] Импортировано { $count } проектов
   *[other] Импортировано { $count } проекта
}
transfer-imported-projects = Импортированные проекты

## Deleting a project

project-delete = Удалить
project-delete-start = В корзину…
project-delete-confirm = { $subprojects ->
    [0] Переместить проект { $name } и { $tasks ->
        [one] его { $tasks } задачу
        [few] его { $tasks } задачи
        [many] его { $tasks } задач
       *[other] его { $tasks } задачи
    } в корзину?
   *[other] Переместить проект { $name }, { $subprojects ->
        [one] его { $subprojects } подпроект
        [few] его { $subprojects } подпроекта
        [many] его { $subprojects } подпроектов
       *[other] его { $subprojects } подпроекта
    } и всё их содержимое в корзину?
} Оттуда их можно восстановить.
project-delete-confirm-button = В корзину
project-deleted = { $subprojects ->
    [0] Проект { $name } перемещён в корзину вместе с { $tasks ->
        [one] { $tasks } задачей
        [few] { $tasks } задачами
        [many] { $tasks } задачами
       *[other] { $tasks } задачи
    }
   *[other] Проект { $name } и подпроекты ({ $subprojects }) перемещены в корзину вместе с { $tasks ->
        [one] { $tasks } задачей
        [few] { $tasks } задачами
        [many] { $tasks } задачами
       *[other] { $tasks } задачи
    }
}
project-delete-title = Удалить { $name }
project-export = Экспорт…
