# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## The Markdown reader

reader-copy = Копировать
reader-copy-code = Копировать код { $language }
reader-copied = Код скопирован
reader-code-plain = Текст
reader-diagram = Диаграмма
reader-diagram-error = Не удаётся нарисовать диаграмму: { $error }
reader-external-image = Внешнее изображение: { $name }. Открыть в браузере
reader-wiki-link = Страница вики { $page }
reader-wiki-missing = Страницы «{ $page }» пока нет.
reader-checkbox = Пункт чек-листа
# Lines wiki macros show in a page in place of their result.
reader-macro-toc-empty = На этой странице пока нет заголовков.
reader-macro-children-empty = У этой страницы нет подстраниц.
reader-macro-include-missing = Страницы «{ $page }» для включения нет.
reader-macro-include-loop = «{ $page }» не включается повторно внутрь самой себя.
reader-macro-include-too-deep = «{ $page }» не включена: вложенность включений — не больше { $max } уровней.
reader-macro-include-too-many = «{ $page }» не включена: страница включает не больше { $max } страниц.
reader-macro-tasks-empty = Подходящих задач нет.
reader-macro-tasks-more =
    { $count ->
        [1] Подходит ещё одна задача.
        [one] Подходит ещё { $count } задача.
        [few] Подходят ещё { $count } задачи.
        [many] Подходят ещё { $count } задач.
       *[other] Подходят ещё { $count } задачи.
    }
reader-macro-tasks-error = Не удаётся показать список задач: { $error }

## Descriptions: editing, conflict copies and history

editor-loading = Загрузка редактора…
description-history = История
description-source = Исходный текст
description-keys = Ctrl+Enter — сохранить · Esc — отменить
description-discard-question = Отбросить ваши изменения?
description-keep-editing = Продолжить
description-discard = Отбросить
description-draft-kept = Несохранённые изменения этого описания сохранились с прошлого раза.
description-draft-continue = Продолжить правку
description-draft-discard = Отбросить их
description-merged = Сохранено и объединено с изменением, сделанным за это время.
description-conflict-saved = Ваша правка столкнулась с другим изменением.
description-conflict-detail = Она сохранена как конфликтная копия; разрешите конфликт под описанием.
description-conflict =
    { $count ->
        [1] Правка этого описания столкнулась с другим изменением и сохранена как конфликтная копия.
        [one] { $count } правка этого описания столкнулась с другими изменениями и сохранена как конфликтная копия.
        [few] { $count } правки этого описания столкнулись с другими изменениями и сохранены как конфликтные копии.
        [many] { $count } правок этого описания столкнулись с другими изменениями и сохранены как конфликтные копии.
       *[other] { $count } правки этого описания столкнулись с другими изменениями и сохранены как конфликтные копии.
    }
description-resolve = Разрешить
description-resolve-title = Конфликтная копия
description-resolve-help =
    { $count ->
        [1] Строки ниже показывают, чем копия отличается от текущего описания. Оставьте описание, примите копию или объедините их вручную.
        [one] Строки ниже показывают, чем последняя из { $count } копии отличается от текущего описания. Оставьте описание, примите копию или объедините их вручную.
        [few] Строки ниже показывают, чем последняя из { $count } копий отличается от текущего описания. Оставьте описание, примите копию или объедините их вручную.
        [many] Строки ниже показывают, чем последняя из { $count } копий отличается от текущего описания. Оставьте описание, примите копию или объедините их вручную.
       *[other] Строки ниже показывают, чем последняя из { $count } копии отличается от текущего описания. Оставьте описание, примите копию или объедините их вручную.
    }
description-copy-diff = Различия между описанием и копией
description-keep-current = Оставить текущее
description-use-copy = Принять копию
description-merge-by-hand = Объединить вручную
description-resolving = Объединение конфликтной копии: текст взят из копии. При сохранении он заменит описание.
description-resolved = Конфликтная копия разрешена
description-close = Закрыть
description-history-help = Выберите две версии, чтобы сравнить их.
description-history-none = Версий пока нет.
description-current = Текущая
description-open-copy = Конфликтная копия
description-revision-line = { $kind } · { $actor } · { $time }
description-kind-normal = Сохранено
description-kind-merged = Объединено
description-kind-conflict = Конфликтная копия
description-kind-restored = Восстановлено
description-kind-resolved = Разрешено
description-comparing = Изменения: { $older } → { $newer }
description-first = Первая версия, { $time }
description-restore = Восстановить эту версию
description-diff = Различия между двумя версиями
description-no-differences = Различий нет.
description-added-line = Добавлено: { $text }
description-removed-line = Удалено: { $text }
history-description-diff = Описание изменено · показать изменения
comment-body = Комментарий
