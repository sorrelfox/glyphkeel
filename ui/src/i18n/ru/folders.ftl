# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Project folders: one level of groups for top-level projects in the
## sidebar. A folder holds projects, never other folders.

sidebar-new-folder = Новая папка
activity-entity-project_folder = Папка
history-field-folder = Папка

folder-new-title = Новая папка
folder-rename-title = Переименовать папку
folder-name = Имя
folder-colour = Цвет
folder-no-colour = Без цвета
folder-create = Создать папку
folder-save = Сохранить
# The menu of a folder row in the sidebar.
folder-menu = Папка
folder-rename = Переименовать…
folder-move-up = Переместить выше
folder-move-down = Переместить ниже
folder-delete = Удалить папку
# In a folder's menu: opens the new-project dialog with this folder chosen.
folder-new-project = Новый проект в этой папке
# The open tasks of all projects in a folder, read out on its row.
folder-open-tasks = { $count ->
    [one] { $count } открытая задача
    [few] { $count } открытые задачи
    [many] { $count } открытых задач
   *[other] { $count } открытой задачи
}

# In the new-project dialog: the folder the new top-level project goes into.
project-folder = Папка
project-folder-none = Без папки

# In the project menu: put a top-level project into a folder, or take it out.
project-move-to-folder = Переместить в папку
project-move-no-folder = Без папки
# In the project menu: one place up or down within its folder (or among the projects in no folder).
project-move-up = Переместить выше
project-move-down = Переместить ниже

toast-folder-created = Папка создана
toast-folder-changed = Папка изменена
toast-folder-moved = Папка перемещена
toast-folder-deleted = { $count ->
    [0] Папка удалена
    [1] Папка удалена, её проект снова на верхнем уровне
    [one] Папка удалена, её { $count } проект снова на верхнем уровне
    [few] Папка удалена, её { $count } проекта снова на верхнем уровне
    [many] Папка удалена, её { $count } проектов снова на верхнем уровне
   *[other] Папка удалена, её { $count } проекта снова на верхнем уровне
}
toast-project-moved-to-folder = Проект перемещён
