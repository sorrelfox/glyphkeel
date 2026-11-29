# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Approvals: changes agents proposed, waiting for the person

view-approvals = Одобрения
action-approvals = Одобрения
approvals-badge = { $count ->
    [1] Одно изменение ждёт вашего одобрения
    [one] { $count } изменение ждёт вашего одобрения
    [few] { $count } изменения ждут вашего одобрения
    [many] { $count } изменений ждут вашего одобрения
   *[other] { $count } изменения ждут вашего одобрения
}
approvals-toolbar = Предложенные изменения
approvals-filter = Показать
approvals-filter-pending = Ожидают
approvals-filter-approved = Одобрены
approvals-filter-rejected = Отклонены
approvals-filter-expired = Истекли
approvals-about = Изменения, предложенные агентами, ждут здесь, пока вы их не одобрите или не отклоните. Одобренное изменение выполняется от имени агента, а в его истории отмечается, что его одобрили вы.
approvals-none = Нет изменений, ожидающих вашего одобрения.
approvals-none-decided = Таких нет.
approvals-session = { $agent } · сеанс { $session }
approvals-session-count = { $count ->
    [1] Одно изменение
    [one] { $count } изменение
    [few] { $count } изменения
    [many] { $count } изменений
   *[other] { $count } изменения
}
approvals-approve = Одобрить
approvals-approve-anyway = Всё равно одобрить
approvals-approve-all = Одобрить все в этом сеансе
approvals-reject = Отклонить…
approvals-being-approved = Одобряется…
approvals-interrupted = Одобрение началось { $time } и было прервано: выполнявшая его программа остановилась. Проверьте по журналу активности, было ли сделано изменение, затем отложите его. Само оно больше не выполнится.
approvals-set-aside = Отложить…
approvals-set-aside-title = Отложить изменение
approvals-set-aside-confirm = Отложить
approvals-last-error = Последнее одобрение не удалось: { $error }
approvals-open-task = Открыть задачу
approvals-proposed = Предложено: { $time }
approvals-expires = Истекает: { $time }
approvals-decided = { $status ->
    [approved] Одобрено: { $time }
    [rejected] Отклонено: { $time }
   *[expired] Истекло: { $time }
}
approvals-reason = Причина: { $reason }
approvals-no-preview = Это изменение работает с файлами вне рабочего пространства, поэтому предпросмотра нет.
approvals-no-changes = Предпросмотр не нашёл, что менять.
approvals-new-item = Новое: { $entity }
approvals-field = { $field }: { $before } → { $after }
approvals-field-new = { $field }: { $after }
approvals-conflicts = { $count ->
    [1] Одно поле изменилось с тех пор, как агент это предложил. Одобрение его перезапишет.
    [one] { $count } поле изменилось с тех пор, как агент это предложил. Одобрение их перезапишет.
    [few] { $count } поля изменились с тех пор, как агент это предложил. Одобрение их перезапишет.
    [many] { $count } полей изменились с тех пор, как агент это предложил. Одобрение их перезапишет.
   *[other] { $count } поля изменились с тех пор, как агент это предложил. Одобрение их перезапишет.
}
approvals-conflict = { $field }: { $then } при предложении, { $now } сейчас
approvals-changes = Что меняется
approvals-reject-title = Отклонить изменение
approvals-reject-reason = Причина для агента (необязательно)
approvals-reject-confirm = Отклонить
approvals-approved-toast = { $count ->
    [1] Изменение одобрено и выполнено.
    [one] { $count } изменение одобрено и выполнено.
    [few] { $count } изменения одобрены и выполнены.
    [many] { $count } изменений одобрено и выполнено.
   *[other] { $count } изменения одобрено и выполнено.
}
approvals-not-approved = { $count ->
    [1] Одно изменение не выполнено.
    [one] { $count } изменение не выполнено.
    [few] { $count } изменения не выполнены.
    [many] { $count } изменений не выполнено.
   *[other] { $count } изменения не выполнено.
}
approvals-rejected-toast = { $count ->
    [1] Изменение отклонено.
    [one] { $count } изменение отклонено.
    [few] { $count } изменения отклонены.
    [many] { $count } изменений отклонено.
   *[other] { $count } изменения отклонено.
}

## What a proposed change does, by operation; others show the engine's summary

approvals-op-task-create = Создать задачу
approvals-op-task-update = Изменить задачу
approvals-op-task-move = Переместить задачу
approvals-op-task-delete = Переместить задачи в корзину
approvals-op-task-bulk-update = Изменить несколько задач
approvals-op-task-duplicate = Дублировать задачу
approvals-op-task-claim = Взять задачу
approvals-op-task-release = Освободить задачу
approvals-op-checklist-update = Изменить чек-лист
approvals-op-relation-add = Связать задачи
approvals-op-relation-remove = Убрать связь задач
approvals-op-comment-add = Добавить комментарий
approvals-op-comment-update = Изменить комментарий
approvals-op-comment-delete = Удалить комментарий
approvals-op-time-log = Записать время
approvals-op-project-create = Создать проект
approvals-op-project-update = Изменить проект
approvals-op-project-delete = Удалить проект
approvals-op-wiki-create = Создать страницу вики
approvals-op-wiki-update = Изменить страницу вики
approvals-op-wiki-delete = Переместить страницу вики в корзину
approvals-op-file-attach = Прикрепить файл
approvals-op-file-delete = Удалить файл
approvals-op-trash-purge = Удалить из корзины навсегда
approvals-op-history-revert = Откатить изменения

## History

history-approved-by-you = Вы одобрили это изменение, предложенное агентом.
activity-entity-proposal = Предложенное изменение
activity-proposal-pending = Изменение предложено
activity-proposal-approved = Предложение одобрено
activity-proposal-rejected = Предложение отклонено

## Preferences

agents-approvals = Изменения требуют одобрения
agents-approvals-about = Изменения агентов с этим профилем ждут в разделе «Одобрения», пока вы их не одобрите или не отклоните. Удаления — это перемещение в корзину и удаление навсегда. Агенты только для чтения смогут тогда предлагать то, что может делать стандартный агент.
agents-approvals-read-only = Агенты только для чтения
agents-approvals-standard = Стандартные агенты
agents-approvals-full = Агенты с полным доступом
agents-approvals-off = Выкл.
agents-approvals-destructive = Только удаления
agents-approvals-all-writes = Все изменения
agents-approvals-days = Предложения истекают через
agents-approvals-days-about = Предложение, по которому никто не решил, истекает и остаётся в записи сеанса агента.
agents-approvals-days-unit = { $count ->
    [one] день
    [few] дня
    [many] дней
   *[other] дня
}
