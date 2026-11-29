# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The lock screen, and Preferences, Security: the workspace's encryption
# and the app lock.

## The lock screen

lock-title = Glyphkeel заблокирован
lock-about = Введите парольную фразу, чтобы продолжить. До тех пор данные пространства скрыты.
lock-workspace-title = Это пространство зашифровано
lock-workspace-about = Введите его парольную фразу, чтобы открыть его.
lock-passphrase = Парольная фраза
lock-unlock = Разблокировать
lock-open = Открыть

## Preferences, Security

preferences-page-security = Безопасность
security-encryption = Шифрование
security-encryption-lead = Зашифрованное пространство нельзя прочитать без парольной фразы. Его файлы, миниатюры и экспорт тоже шифруются. Для самой надёжной защиты используйте ещё и зашифрованный диск.
security-encryption-state = Шифрование пространства
security-is-encrypted = Пространство зашифровано.
security-is-plain = Пространство не зашифровано.
security-unavailable = Эта сборка Glyphkeel не умеет шифровать пространства.
security-encrypt = Зашифровать…
security-change = Сменить фразу…
security-decrypt = Расшифровать…
security-encrypt-submit = Зашифровать
security-change-submit = Сменить фразу
security-decrypt-submit = Расшифровать
security-encrypt-warning = Если парольная фраза потеряна, пространство больше не открыть. Сначала создаётся резервная копия. Прежде чем продолжить, закройте другие команды Glyphkeel и серверы агентов, работающие с этим пространством.
security-decrypt-warning = Пространство снова будет храниться незашифрованным. Сначала создаётся резервная копия, а резервные копии остаются зашифрованными.
security-current = Текущая парольная фраза
security-new = Новая парольная фраза
security-again = Повторите парольную фразу
security-mismatch = Парольные фразы не совпадают.
security-cancel = Отмена
security-encrypted = Пространство зашифровано. Резервная копия, созданная перед этим: { $backup }.
security-changed = Парольная фраза изменена. Резервная копия, созданная перед этим: { $backup }.
security-decrypted = Пространство больше не зашифровано. Резервная копия, созданная перед этим: { $backup }.
security-backups-left-plain = { $count ->
        [1] Одну старую резервную копию не удалось зашифровать.
        [one] { $count } старую резервную копию не удалось зашифровать.
        [few] { $count } старые резервные копии не удалось зашифровать.
        [many] { $count } старых резервных копий не удалось зашифровать.
       *[other] { $count } старой резервной копии не удалось зашифровать.
    }
security-files-left = { $count ->
        [1] Один файл не удалось преобразовать, он оставлен как был.
        [one] { $count } файл не удалось преобразовать, он оставлен как был.
        [few] { $count } файла не удалось преобразовать, они оставлены как были.
        [many] { $count } файлов не удалось преобразовать, они оставлены как были.
       *[other] { $count } файла не удалось преобразовать, они оставлены как были.
    }
security-lock = Блокировка приложения
security-lock-after = Блокировать при простое
security-lock-after-about = Блокировать приложение, если столько времени не было нажатий клавиш и щелчков.
security-lock-needs-passphrase = Чтобы пользоваться блокировкой, задайте для неё парольную фразу или зашифруйте пространство.
security-lock-never = Никогда
security-lock-minutes = { $minutes ->
        [1] Через минуту
        [one] Через { $minutes } минуту
        [few] Через { $minutes } минуты
        [many] Через { $minutes } минут
       *[other] Через { $minutes } минуты
    }
security-lock-passphrase = Парольная фраза блокировки
security-lock-passphrase-about = Парольная фраза, которая разблокирует приложение. Зашифрованное пространство вместо неё разблокируется своей парольной фразой.
security-lock-passphrase-set = Парольная фраза задана.
security-lock-passphrase-set-button = Задать…
security-lock-passphrase-change = Сменить…
security-lock-passphrase-submit = Сохранить
security-lock-passphrase-remove-hint = Оставьте новую парольную фразу пустой, чтобы удалить её.
security-lock-now = Заблокировать сейчас
security-lock-now-about = Скрыть пространство, пока парольная фраза не будет введена снова.
security-lock-now-button = Заблокировать
