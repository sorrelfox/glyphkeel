# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The search page, the sidebar's search field, and wiki pages opened read
# only from a link or a search result.

view-search = Поиск
sidebar-search-label = Поиск по пространству
sidebar-search-results = Подсказки
sidebar-search-everything = Искать везде «{ $query }»

## The search page

search-field = Поиск
search-placeholder = Слова, "фраза" или ключ, например TM-41
search-kinds = Где искать
search-kind-all = Везде
search-kind-task = Задачи
search-kind-comment = Комментарии
search-kind-wiki = Вики
search-kind-file = Файлы
search-kind-project = Проекты
search-kind-one-task = Задача
search-kind-one-comment = Комментарий
search-kind-one-wiki = Страница вики
search-kind-one-file = Файл
search-kind-one-project = Проект
search-project = Проект
search-all-projects = Все проекты
search-hint = Введите слова, чтобы искать в задачах, комментариях, страницах вики, файлах и проектах.
search-nothing = По запросу «{ $text }» ничего не найдено.
search-count = { $count ->
    [one] { $count } результат
    [few] { $count } результата
    [many] { $count } результатов
   *[other] { $count } результата
  }
search-results = Результаты поиска
search-more = Показать ещё
search-where = { $project } · { $status }
search-in-comment = Комментарий:
# Before the words around a match inside an attached file.
search-in-file = В файле { $file } задачи { $task }:
search-in-page-file = В файле { $file }:

## A wiki page, read only

wiki-page = Страница вики
wiki-loading = Загрузка страницы…
wiki-not-found = Страницы вики «{ $page }» нет.
wiki-updated = Изменена { $time }
wiki-empty = На этой странице пока нет текста.
wiki-text = Текст страницы { $page }
