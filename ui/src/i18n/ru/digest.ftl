# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# The digest at the top of Today: what agents, automation rules, reminders
# and the command line did while the person was away; the sidebar's Inbox;
# and the activity log of one agent session.

## The panel

digest-title = Пока вас не было
# $time is a moment, formatted for the locale.
digest-since = С { $time }
digest-dismiss = Отметить как просмотренное
digest-dismiss-about = Сводка начнётся заново с этого момента; более поздние изменения появятся здесь.

## Agents

digest-agents = Агенты
digest-agents-summary = { $sessions ->
    [1] Один сеанс агента изменил { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [one] { $sessions } сеанс агентов изменил { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [few] { $sessions } сеанса агентов изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [many] { $sessions } сеансов агентов изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
   *[other] { $sessions } сеанса агентов изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
  }
digest-session-changes = { $tasks ->
    [0] { $changes ->
        [1] Одно изменение
        [one] { $changes } изменение
        [few] { $changes } изменения
        [many] { $changes } изменений
       *[other] { $changes } изменения
    }
    [1] { $changes ->
        [1] Одно изменение в одной задаче
        [one] { $changes } изменение в одной задаче
        [few] { $changes } изменения в одной задаче
        [many] { $changes } изменений в одной задаче
       *[other] { $changes } изменения в одной задаче
    }
    [one] { $changes ->
        [1] Одно изменение в { $tasks } задаче
        [one] { $changes } изменение в { $tasks } задаче
        [few] { $changes } изменения в { $tasks } задаче
        [many] { $changes } изменений в { $tasks } задаче
       *[other] { $changes } изменения в { $tasks } задаче
    }
    [few] { $changes ->
        [1] Одно изменение в { $tasks } задачах
        [one] { $changes } изменение в { $tasks } задачах
        [few] { $changes } изменения в { $tasks } задачах
        [many] { $changes } изменений в { $tasks } задачах
       *[other] { $changes } изменения в { $tasks } задачах
    }
    [many] { $changes ->
        [1] Одно изменение в { $tasks } задачах
        [one] { $changes } изменение в { $tasks } задачах
        [few] { $changes } изменения в { $tasks } задачах
        [many] { $changes } изменений в { $tasks } задачах
       *[other] { $changes } изменения в { $tasks } задачах
    }
   *[other] { $changes ->
        [1] Одно изменение в { $tasks } задачах
        [one] { $changes } изменение в { $tasks } задачах
        [few] { $changes } изменения в { $tasks } задачах
        [many] { $changes } изменений в { $tasks } задачах
       *[other] { $changes } изменения в { $tasks } задачах
    }
  }
digest-session-running = Ещё работает
digest-session-reverted = Откачено
# $time is the moment of the session's latest change.
digest-session-last = Последнее изменение: { $time }
digest-open-activity = Открыть в «Активности»
# The button's name starts with its visible text, then names the session.
digest-open-activity-label = Открыть в «Активности»: { $name }
digest-revert-session = Откатить сеанс
digest-revert-session-label = Откатить сеанс: { $name }
digest-reverted-toast = { $count ->
    [1] Одно изменение откачено.
    [one] { $count } изменение откачено.
    [few] { $count } изменения откачены.
    [many] { $count } изменений откачено.
   *[other] { $count } изменения откачено.
  }
digest-revert-skipped = { $count ->
    [1] Одно изменение оставлено как есть: с тех пор его что-то изменило.
    [one] { $count } изменение оставлено как есть: с тех пор их что-то изменило.
    [few] { $count } изменения оставлены как есть: с тех пор их что-то изменило.
    [many] { $count } изменений оставлено как есть: с тех пор их что-то изменило.
   *[other] { $count } изменения оставлено как есть: с тех пор их что-то изменило.
  }
digest-more-tasks = { $count ->
    [1] и ещё одна задача
    [one] и ещё { $count } задача
    [few] и ещё { $count } задачи
    [many] и ещё { $count } задач
   *[other] и ещё { $count } задачи
  }

## Automation

digest-automation = Автоматизация
digest-automation-summary = { $rules ->
    [1] Одно правило сработало { $runs ->
        [1] один раз.
        [one] { $runs } раз.
        [few] { $runs } раза.
        [many] { $runs } раз.
       *[other] { $runs } раза.
    }
    [one] { $rules } правило сработало { $runs ->
        [1] один раз.
        [one] { $runs } раз.
        [few] { $runs } раза.
        [many] { $runs } раз.
       *[other] { $runs } раза.
    }
    [few] { $rules } правила сработали { $runs ->
        [1] один раз.
        [one] { $runs } раз.
        [few] { $runs } раза.
        [many] { $runs } раз.
       *[other] { $runs } раза.
    }
    [many] { $rules } правил сработали { $runs ->
        [1] один раз.
        [one] { $runs } раз.
        [few] { $runs } раза.
        [many] { $runs } раз.
       *[other] { $runs } раза.
    }
   *[other] { $rules } правила сработали { $runs ->
        [1] один раз.
        [one] { $runs } раз.
        [few] { $runs } раза.
        [many] { $runs } раз.
       *[other] { $runs } раза.
    }
  }
digest-automation-failures = { $count ->
    [1] Один запуск не удался.
    [one] { $count } запуск не удался.
    [few] { $count } запуска не удались.
    [many] { $count } запусков не удались.
   *[other] { $count } запуска не удались.
  }
digest-rule-runs = { $runs ->
    [1] Один запуск
    [one] { $runs } запуск
    [few] { $runs } запуска
    [many] { $runs } запусков
   *[other] { $runs } запуска
  }
digest-rule-failures = { $count ->
    [1] Один неудачный
    [one] { $count } неудачный
    [few] { $count } неудачных
    [many] { $count } неудачных
   *[other] { $count } неудачного
  }
digest-rule-log = Журнал запусков
digest-rule-log-label = Журнал запусков: { $name }
digest-rule-revert = Откатить его изменения
digest-rule-revert-label = Откатить его изменения: { $name }

## Reminders and due dates

digest-due = Напоминания и сроки
digest-reminders-summary = { $count ->
    [1] Сработало одно напоминание.
    [one] Сработало { $count } напоминание.
    [few] Сработали { $count } напоминания.
    [many] Сработали { $count } напоминаний.
   *[other] Сработали { $count } напоминания.
  }
digest-became-due-summary = { $count ->
    [1] У одной задачи наступил срок.
    [one] У { $count } задачи наступил срок.
    [few] У { $count } задач наступил срок.
    [many] У { $count } задач наступил срок.
   *[other] У { $count } задачи наступил срок.
  }
digest-due-overdue = Просрочено
digest-due-today = На сегодня
digest-reminder = Напоминание

## The command line

digest-cli = Командная строка
digest-cli-summary = { $commands ->
    [1] Одна команда изменила { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [one] { $commands } команда изменила { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [few] { $commands } команды изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
    [many] { $commands } команд изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
   *[other] { $commands } команды изменили { $changes ->
        [1] один элемент
        [one] { $changes } элемент
        [few] { $changes } элемента
        [many] { $changes } элементов
       *[other] { $changes } элемента
    }.
  }
digest-cli-revert = Откатить эти изменения

## The sidebar

sidebar-inbox = Входящие

## The activity log of one agent session

activity-session-only = Только изменения одного сеанса агента
activity-session-all = Показать все изменения
