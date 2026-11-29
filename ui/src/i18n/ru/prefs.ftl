# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Preferences: language, notifications and shortcuts

preferences-page-language = Язык
preferences-language-group = Язык
preferences-language = Язык интерфейса
preferences-language-about = Применяется сразу. Другие языки появятся с переводами.
preferences-language-system = Системный ({ $language })
preferences-language-pseudo = Псевдолокаль (для проверки)
preferences-formats = Даты и числа
preferences-formats-about = Записываются так, как принято в системной локали { $locale }.

preferences-notifications-group = Уведомления

preferences-page-shortcuts = Сочетания клавиш
preferences-shortcuts-search = Поиск сочетаний
preferences-shortcuts-none = Подходящих сочетаний нет.
preferences-shortcuts-later = Менять клавиши сочетаний можно будет в одной из следующих версий.

## Preferences: Calendar feeds. A feed is an .ics file that calendar
## programs (GNOME Calendar, Thunderbird, Evolution) subscribe to.

preferences-page-calendar = Календарные ленты
calendar-feeds-title = Календарные ленты
calendar-feeds-about = Лента записывает даты задач, найденных запросом, в файл .ics и обновляет его, пока работает приложение. Добавьте файл в программу-календарь как календарь на этом компьютере. Сервер и сеть не нужны.
calendar-feeds-encrypted = Это пространство зашифровано, а файлы лент — нет. Лента показывает названия задач, только если вы это разрешите; иначе используйте «Скрыть названия».
calendar-feeds-none = Календарных лент пока нет.
calendar-feed-new = Новая календарная лента
calendar-feed-new-about = Выберите задачи запросом, например is:open has:due или project:TM.
calendar-feed-edit = Изменить
calendar-feed-edit-named = Изменить { $name }
calendar-feed-edit-title = Изменить календарную ленту
calendar-feed-delete = Удалить
calendar-feed-delete-named = Удалить { $name }
calendar-feed-deleted = Календарная лента удалена: { $name }
calendar-feed-saved = Календарная лента сохранена. Её файл записан.
calendar-feed-copy-path = Копировать путь к файлу
calendar-feed-path-copied = Путь к файлу скопирован
calendar-feed-open-folder = Открыть папку
calendar-feed-status-off = Выключена: файл не обновляется.
calendar-feed-status-held = Приостановлена: пространство зашифровано, а названия не разрешены.
calendar-feed-status-error = Не записана: { $error }
calendar-feed-status-written = Записана { $at }
calendar-feed-status-waiting = Ещё не записана
calendar-feed-field-name = Название
calendar-feed-query = Запрос
calendar-feed-query-about = Участвуют только задачи с датой.
calendar-feed-holds = Параметры
calendar-feed-option-spans = От начала до срока одним событием
calendar-feed-option-milestones = Все открытые вехи
calendar-feed-option-versions = Даты версий
calendar-feed-option-sprints = Спринты
calendar-feed-option-alarms = Сигналы из моих напоминаний
calendar-feed-option-hide-titles = Скрыть названия
calendar-feed-closed-days = Хранить закрытые задачи
calendar-feed-closed-days-about = Сколько дней закрытая задача остаётся в ленте; 0 исключает закрытые задачи.
calendar-feed-days = { $count ->
        [one] день
        [few] дня
        [many] дней
       *[other] дня
    }
calendar-feed-folder = Папка
calendar-feed-folder-about = Куда записывается файл .ics.
calendar-feed-folder-default = По умолчанию
calendar-feed-enabled = Обновлять файл
calendar-feed-plaintext-row = Названия открытым текстом
calendar-feed-plaintext-about = Любой, кто может читать папку, прочтёт названия в файле.
calendar-feed-plaintext-allow = Разрешить названия в незашифрованном файле
calendar-feed-cancel = Отмена
calendar-feed-save = Сохранить
calendar-feed-save-in-folder = Сохранить в папку…
calendar-setup-title = Как добавить ленту в программу-календарь
calendar-setup-gnome = GNOME Calendar
calendar-setup-gnome-steps = Настройки календаря, «Добавить календарь», «Из файла или URL»: укажите путь к файлу как адрес file://. GNOME Calendar перечитывает файл, когда он меняется.
calendar-setup-thunderbird = Thunderbird
calendar-setup-thunderbird-steps = «Новый календарь», «В сети», «iCalendar (ICS)»: укажите путь к файлу как адрес file:// и задайте частоту обновления.
calendar-setup-evolution = Evolution
calendar-setup-evolution-steps = «Создать», «Календарь», тип «В Интернете»: укажите путь к файлу как адрес file:// и задайте частоту обновления.

## Preferences: About. The licence's name, "GNU General Public License", is
## kept in English where no official translation of the licence exists.

preferences-page-about = О программе
about-group = О Glyphkeel
about-version = Версия
about-licence = Лицензия
about-licence-about = Glyphkeel — свободная программа под лицензией GNU General Public License версии 3 или более поздней: её можно распространять и изменять на её условиях. Она поставляется без каких-либо гарантий.
about-show-licence = Показать лицензию
about-licence-title = GNU General Public License
about-source = Исходный код
about-source-about = Полный исходный код этой версии под той же лицензией.
about-source-open = Открыть в браузере
about-source-failed = Не удалось открыть адрес.
about-notices = Сторонние компоненты
about-notices-about = Программы других авторов, входящие в Glyphkeel, с их лицензиями.
about-show-notices = Показать уведомления
about-back = Назад
about-loading = Загрузка…
# $file is a file name, such as THIRD-PARTY-NOTICES.txt.
about-text-elsewhere = Показывается в настольном приложении. Файл { $file } также входит в исходный код Glyphkeel.
# $years is the years of the copyright, such as 2026.
about-copyright = Copyright © { $years } Glyphkeel contributors

## Preferences: the estimate hint, a personal choice

preferences-estimates = Оценки
preferences-estimate-hint = Показывать, как обычно сбываются оценки
preferences-estimate-hint-about = В панели задачи, рядом с оценкой: как время, учтённое на закрытых задачах того же типа, соотносилось с их оценками. Только для вас, на этом компьютере.
