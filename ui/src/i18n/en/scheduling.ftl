# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors

## Working-day calendars and automatic scheduling

project-settings-schedule = Schedule
workdays-scheduling = Scheduling
workdays-auto = Schedule automatically
workdays-auto-about = When a task's dates or estimate change, the tasks that wait for it move later on working days, in the same change. Tasks scheduled by hand stay.
workdays-auto-on = The project schedules automatically now
workdays-auto-off = The project no longer schedules automatically
workdays-week = Working week
workdays-own = Own working days
workdays-own-about = Off: the project follows the workspace's working days.
workdays-days = Working days
workdays-days-about = The critical path and automatic scheduling count these days only.
workdays-changed = Working days changed
workdays-holidays = Holidays
workdays-holidays-none = No holidays yet
# A project's own holiday in its list: its name, and the project it belongs to.
workdays-holiday-project = { $name } ({ $project })
workdays-holiday-remove = Remove the holiday on { $day }
workdays-holiday-add = Add a holiday
workdays-holiday-day = Day
workdays-holiday-name = Name
workdays-holiday-add-button = Add
workdays-holiday-added = { $day } is a holiday now
workdays-holiday-removed = { $day } is no longer a holiday
workdays-import = Import holidays
workdays-import-about = From a calendar file (.ics) on this computer; nothing is downloaded.
workdays-import-path = File name in the exports folder
workdays-import-choose = Choose a file…
workdays-import-found =
    { $count ->
        [one] { $file }: one new holiday
       *[other] { $file }: { $count } new holidays
    }{ $skipped ->
        [0] {""}
        [one] , one day is a holiday already
       *[other] , { $skipped } days are holidays already
    }
workdays-import-run =
    { $count ->
        [one] Import one holiday
       *[other] Import { $count } holidays
    }
workdays-imported =
    { $count ->
        [one] Imported one holiday
       *[other] Imported { $count } holidays
    }

## The Gantt chart: scheduling

gantt-schedule-automatically = Schedule automatically
gantt-tip-working-days =
    { $count ->
        [one] One working day
       *[other] { $count } working days
    }
gantt-tip-pinned = Scheduled by hand
prop-pinned = Scheduled by hand
schedule-reschedule-button = Reschedule all…
schedule-reschedule-title = Reschedule all
schedule-reschedule-about = Every task moves to begin on the working day after its blockers end, plus the lag, and keeps its length in working days. Closed tasks and tasks scheduled by hand stay.
schedule-reschedule-earlier = Also move tasks earlier
schedule-reschedule-reading = Working out what would move…
schedule-reschedule-summary =
    { $count ->
        [0] Nothing needs to move.
        [one] One task would move:
       *[other] { $count } tasks would move:
    }
schedule-reschedule-list = Tasks that would move
schedule-moved-later =
    { $days ->
        [one] one day later, to { $from } – { $to }
       *[other] { $days } days later, to { $from } – { $to }
    }
schedule-moved-earlier =
    { $days ->
        [one] one day earlier, to { $from } – { $to }
       *[other] { $days } days earlier, to { $from } – { $to }
    }
schedule-reschedule-run =
    { $count ->
        [0] Move
        [one] Move one task
       *[other] Move { $count } tasks
    }
schedule-rescheduled =
    { $count ->
        [one] Moved one task
       *[other] Moved { $count } tasks
    }
history-moved-by-scheduling = Moved by scheduling
history-field-pinned = Scheduled by hand
history-field-schedule_automatically = Schedule automatically
history-field-work_days = Working days

## The Gantt chart: groups by project, and PDF

# A project's group row on the timeline of several projects.
gantt-group-project =
    { $count ->
        [one] { $name } ({ $key }): one task
       *[other] { $name } ({ $key }): { $count } tasks
    }
gantt-project-fold = Fold { $project }
gantt-project-unfold = Unfold { $project }
gantt-export-pdf = PDF file…
gantt-export-file-pdf = { $project } Gantt chart { $date }.pdf
gantt-pdf-title = Save as PDF
gantt-pdf-save = Save
gantt-pdf-paper = Paper
gantt-pdf-paper-a4 = A4
gantt-pdf-paper-letter = Letter
gantt-pdf-layout = Layout
gantt-pdf-layout-pages = Pages across time
gantt-pdf-layout-fit = Fit on one page
gantt-pdf-pages =
    { $count ->
        [one] One page, landscape
       *[other] { $count } pages, landscape
    }
gantt-pdf-about = The chart prints in the light theme, with the task table repeated on every page.
# A page's title in a PDF of several pages.
gantt-pdf-page-title = { $title } · page { $page } of { $count }

## The timeline of several projects

timeline-title = Timeline
timeline-toolbar = Timeline
timeline-status =
    { $projects ->
        [one] One project
       *[other] { $projects } projects
    }, { $tasks ->
        [one] one task with dates
       *[other] { $tasks } tasks with dates
    }
timeline-status-none = No projects chosen
timeline-moved = { $key } moved
timeline-export-file = Timeline { $date }.png
timeline-export-file-pdf = Timeline { $date }.pdf
timeline-view-none = Chosen projects
timeline-pick = Projects
timeline-pick-label = Projects: { $picked }
timeline-pick-nothing = none
timeline-pick-folders = A folder's projects
timeline-pick-projects = Projects
timeline-choose = Choose projects, or a folder, to see them on one timeline.
folder-timeline = Timeline
my-work-timeline = Timeline
