# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Messages of the engine's search, Today and wiki operations and of dates,
# in English. The engine renders them in English for the command line and
# agents and adds the message's ID and arguments to the error, so the app
# can show its own translation. One message per line; placeables are
# { $name }.

## Lists

list-limit = Ask for 1 to { $max } items at once.
list-group-field-and-grouping = Group by a field or by a custom field, not both.
list-group-field-unknown = There is no custom field "{ $field }" to group by.
list-group-field-kind = Lists can be grouped by select and yes/no fields; { $field } is neither.
list-cursor = This is not a cursor from an earlier page.

## Search

search-empty = Type something to search for.

## Dates

date-invalid = "{ $text }" is not a date. Write 2026-12-31, or today, fri, next mon, in 3d, +3d.

## Revisions

revision-not-found = There is no revision "{ $revision }" of this text.

## Wiki

wiki-title-empty = A page needs a title.
wiki-title-too-long = The title is { $length } characters long; the limit is { $max }.
wiki-title-reserved = A page title can't contain "{ $char }", because links to pages use it.
wiki-title-taken = Project { $project } already has a page called "{ $title }".
wiki-page-not-found = Project { $project } has no page "{ $page }".
wiki-page-id-not-found = There is no page with the ID { $page }.
wiki-project-needed = Name the project of page "{ $page }", or give the page's ID.
wiki-parent-loop = A page can't be put inside itself or inside a page it holds.
wiki-parent-other-project = The parent page "{ $page }" is in another project.
wiki-too-deep = Pages can be nested at most { $max } deep.
wiki-sibling-not-found = "{ $page }" is not a page next to this one.
wiki-body-and-edits = Give a new body or edits, not both.

## Trash

trash-tasks-count = Name 1 to { $max } tasks.
trash-items-count = Name 1 to { $max } entries of the trash.
trash-item-not-found = There is nothing in the trash with the ID { $item }.
trash-project-needs-full = Deleting a project needs the full profile.
trash-project-count = { $count ->
        [one] { $project } and its sub-projects hold one task, not { $expected }; nothing was deleted.
       *[other] { $project } and its sub-projects hold { $count } tasks, not { $expected }; nothing was deleted.
    }
trash-project-count-hint = Check the project again and repeat with the right count.
task-day-limit = { $count ->
        [one] This session created one task in the last 24 hours; an agent may create { $max } a day.
       *[other] This session created { $count } tasks in the last 24 hours; an agent may create { $max } a day.
    }
task-day-limit-hint = { $hours ->
        [one] Wait an hour before creating more, or ask the person to create them.
       *[other] Wait { $hours } hours before creating more, or ask the person to create them.
    }
trash-call-limit = { $count ->
        [one] This would move one item to the trash; your profile allows { $max } per call.
       *[other] This would move { $count } items to the trash; your profile allows { $max } per call.
    }
trash-call-limit-hint = Delete fewer items per call.
trash-hour-limit = { $count ->
        [one] This session moved one item to the trash in the last hour; your profile allows { $max } an hour.
       *[other] This session moved { $count } items to the trash in the last hour; your profile allows { $max } an hour.
    }
trash-hour-limit-hint = { $seconds ->
        [one] Wait one second before deleting more.
       *[other] Wait { $seconds } seconds before deleting more.
    }
trash-needs-full-hint = Ask the person to do it, or to allow the full profile.
trash-item-not-found-hint = List the trash with list_trash, or `glyphkeel trash list`.
trash-restore-task-first = This can't come back on its own: its task { $container } is in the trash too.
trash-restore-page-first = This page can't come back on its own: the page "{ $container }" that holds it is in the trash too.
trash-restore-project-first = This can't come back on its own: its project { $container } is in the trash too.
trash-restore-owner-first = This file can't come back on its own: what it is attached to is in the trash too.
trash-restore-file-first = This version can't come back on its own: its file "{ $container }" is in the trash. Restore the file first.
trash-purge-all-agents = Agents purge only entries they name; the person empties the whole trash.
trash-purge-all-agents-hint = Name the entries to purge in `items`.
trash-purge-all-and-items = Name entries or ask for the whole trash, not both.
trash-restore-first-hint = Restore what holds it first; that brings it back too.

## Backups

backup-storage = The backup could not be made or read: { $error }
backup-check-failed = The new backup failed SQLite's integrity check, so it was not kept.
backup-safety-failed = { $count ->
        [one] This change touches one item, and the safety backup made before large changes by agents failed, so nothing was changed: { $error }
       *[other] This change touches { $count } items, and the safety backup made before large changes by agents failed, so nothing was changed: { $error }
    }
backup-safety-failed-hint = Check that the backup folder has room and can be written to, then try again.
backup-safety-pending = { $count ->
        [one] A safety backup is needed before this change to one item.
       *[other] A safety backup is needed before this change to { $count } items.
    }
backup-not-found = There is no backup "{ $name }".
backup-not-found-hint = List the backups with `glyphkeel backup list`.
backup-restore-app-only = { $op } is available in the app only.
backup-restore-app-open = The app has this workspace open, so it can't be restored from the command line.
backup-restore-app-open-hint = Restore from the app, or close it first.
backup-copy-failed = { $path } could not be copied: { $error }
backup-restore-damaged = The backup "{ $name }" is damaged and can't be restored.
backup-restore-missing-files = { $count ->
        [one] The backup "{ $name }" lacks one of its stored files and can't be restored.
       *[other] The backup "{ $name }" lacks { $count } of its stored files and can't be restored.
    }
backup-folder-not-absolute = "{ $path }" is not a full path; give one that starts at the root, such as /home/me/Backups.
backup-folder-inside-workspace = { $path } is inside the workspace's own folder; choose a folder outside it.
backup-folder-unwritable = Backups can't be written to { $path }: { $error }

## Calendar feeds

calendar-feed-not-found = There is no calendar feed "{ $id }".
calendar-folder-missing = { $path } is not a folder that exists; choose one that does.
calendar-feed-name = A calendar feed needs a name of 1 to 100 characters.
calendar-feed-query-long = The query is too long; keep it under 2,000 characters.
calendar-feed-too-many = One person can keep at most { $max } calendar feeds.
calendar-feed-plaintext = The workspace is encrypted, but the feed file is not: anyone who can read the folder can read the task titles in it. Allow that, or hide the titles.

## Calendar feed text, as calendar programs show it

calendar-event-task = { $key } { $title }
calendar-event-milestone = ◆ { $key } { $title }
calendar-event-hidden = Task { $key } due
calendar-event-version = Version { $name } ({ $project })
calendar-event-version-hidden = Version due in { $project }
calendar-event-sprint = Sprint { $name } ({ $project })
calendar-event-sprint-hidden = Sprint in { $project }
calendar-description-status = Status: { $status }
calendar-description-priority = Priority: { $priority ->
        [low] low
        [normal] normal
        [high] high
        [urgent] urgent
       *[other] { $priority }
    }
calendar-description-label = Label: { $label }
calendar-description-open = Open in Glyphkeel: { $link }

## Schedule (the Gantt chart)

schedule-scope-needed = Give a `project`, a `query`, or both.
schedule-window-reversed = `to` comes before `from`.
schedule-too-many = The schedule would show { $count } tasks with dates; it shows at most { $max }. Narrow it down with a query.
schedule-starts-before-blocker = { $task } starts on { $start }, before { $blocker } ends on { $end }.
schedule-dependency-loop = { $task } is in a loop of { $count } tasks that block each other.
schedule-starts-before-parent = { $task } starts on { $start }, before its parent { $parent } starts on { $parent_start }.
schedule-ends-after-parent = { $task } ends on { $end }, after its parent { $parent } is due on { $parent_due }.
schedule-overdue = { $task } was due on { $due }.
schedule-no-due-date = { $task } starts on { $start } but has no due date.
schedule-move-loop = { $count ->
        [one] { $task } blocks itself, so the tasks that depend on this one can't be moved.
       *[other] { $task } is in a loop of { $count } tasks that block each other, so the tasks that depend on this one can't be moved.
    }
schedule-move-loop-hint = Remove one of the links in the loop with unlink_tasks first.
schedule-dependent-archived = { $task } depends on this task but stays where it is, because its project { $project } is archived.
schedule-preview-date = { $field } must be a date written as YYYY-MM-DD.
schedule-preview-reversed = The start date comes after the due date.
schedule-target-unknown = "{ $target }" is neither a date, a task key nor a version of the project.
schedule-target-no-date = { $target } has no due date, so the critical path can't count back from it.
schedule-pinned-conflict = { $task } is scheduled by hand, but { $blocker } would push it to { $earliest }, so the change is refused.
schedule-pinned-conflict-hint = Move { $task } yourself, unpin it (update_task with `pinned: false`), or change the link first.

## Working-day calendars

workdays-none = Choose at least one working day of the week.
holiday-name-long = A holiday's name has at most { $max } characters.
holiday-taken = { $day } is a holiday already.
holiday-not-found = There is no holiday "{ $holiday }" in this calendar.
holiday-file-unreadable = { $path } can't be read: { $error }
holiday-file-large = { $path } is too large for a holiday list.
holiday-file-empty = { $path } has no events with dates.
baseline-not-found = There is no baseline "{ $baseline }".
baseline-not-found-hint = Name a baseline of the project given with `project` by its name or its ID; baseline.list lists them.
baseline-name-taken = The project already has a baseline named "{ $baseline }".
baseline-name-taken-hint = Choose another name, or rename or delete that baseline first.
baseline-needs-project = A baseline belongs to one project: give `project` with `baseline`.
git-repository-not-found = No repository "{ $repository }" is linked here.
git-repository-not-found-hint = Name a repository linked to the project by its ID, its name or its folder on this computer; git.get lists them.
git-repository-linked = The repository { $path } is already linked to { $project }.
git-repositories-max = A project links at most { $max } repositories.
git-missing = Git could not be started: { $error }
git-missing-hint = Install git, or make sure the program `git` is on the PATH.
git-not-a-repository = { $path } is not inside a git repository.
git-failed = Git refused: { $error }
git-folder-missing = The folder { $path } does not exist.
git-no-folder-here = It has no folder on this computer: choose one to read it here.
git-no-device-settings = This program keeps no folders of repositories.
git-device-settings-write = Can't keep the repository's folder in { $path }: { $error }
git-path-length = A repository's folder has 1 to { $max } characters.
git-web-base = The web address can't be used: { $error }
git-web-both = A web home needs both its kind (`web_kind`) and its address (`web_base`).
git-template = The branch name template can't be used: { $error }
start-status-or-keep = Give `status` or `no_status`, not both.
automation-too-many-keywords = A rule has at most { $max } keywords.
automation-keyword = "{ $keyword }" can't be a keyword: 1 to 40 characters on one line.
gantt-layout-table = The table is { $min } to { $max } pixels wide.
gantt-layout-column = The chart's table has only these columns: { $columns }.
gantt-layout-width = A column is { $min } to { $max } pixels wide.

## Export and import

transfer-rejected-hint = Nothing was imported. Export the data again, or check where the archive came from.
transfer-not-an-archive = This is not a readable archive: { $detail }
transfer-unreadable = The archive could not be read: { $detail }
transfer-encrypted = The archive's entry { $path } is encrypted with zip encryption, which Glyphkeel does not read.
transfer-passphrase-needed = { $path } is an encrypted export. Give the passphrase it was made with.
transfer-passphrase-needed-hint = The passphrase is the one of the workspace it was exported from, at the time of the export.
transfer-encrypted-damaged = The encrypted export { $path } is damaged or was changed.
transfer-encrypt-plain-workspace = Only an encrypted workspace can encrypt an export.
transfer-encrypt-folder = An encrypted export is one .zip file, not a folder.
transfer-encrypt-folder-hint = Choose a .zip file, or turn encryption off for this export.
transfer-file-write-failed = { $path } could not be written: { $error }
transfer-file-exists = { $path } exists already. Choose another name for the encrypted export.
transfer-bad-path = The archive's entry "{ $path }" has an unsafe path.
transfer-link = The archive's entry "{ $path }" is a link or a special file.
transfer-duplicate = The archive holds "{ $path }" twice.
transfer-duplicate-entries = The archive holds two entries with the same name.
transfer-too-many-entries = The archive holds more than { $max } entries.
transfer-too-large = The archive's entries add up to more than { $max } bytes.
transfer-too-many-records = The archive holds more than { $max } records.
transfer-entry-too-large = The archive's entry { $path } is larger than { $max } bytes.
transfer-bomb = The archive's entry { $path } expands far more than any real data does.
transfer-size-mismatch = The archive's entry { $path } doesn't have the size the archive gives for it.
transfer-missing = The archive lacks { $path }.
transfer-unexpected = The archive's entry { $path } is not part of an archive's layout.
transfer-format = This is not an archive of this program (its format is "{ $format }").
transfer-version-newer = The archive is of format version { $version }; this version of the program reads version { $supported }. Update the program to import it.
transfer-version-unknown = The archive's format version { $version } is unknown; this version of the program reads version { $supported }.
transfer-hash = The content of { $path } doesn't match its checksum in the manifest.
transfer-unlisted = The archive's entry { $path } is not listed in the manifest.
transfer-json = { $path }, line { $line }, is not valid: { $detail }
transfer-line-too-long = { $path }, line { $line }, is too long.
transfer-counts = The manifest counts { $said } of "{ $what }", but the archive holds { $found }.
transfer-invalid-manifest-project = { $path }: the project's ID or key differs from the manifest.
transfer-invalid-utf8 = { $path } is not UTF-8 text.
transfer-invalid-stray-description = { $path } is the description of no task in the archive.
transfer-invalid-id = { $path }, line { $line }: "{ $value }" is not an ID.
transfer-invalid-id-twice = { $path }, line { $line }: the ID { $id } is used twice.
transfer-invalid-rank = { $path }, line { $line }: "{ $value }" is not a rank.
transfer-invalid-color = { $path }, line { $line }: "{ $value }" is not a color.
transfer-invalid-icon = { $path }, line { $line }: "{ $value }" is not a project icon.
transfer-invalid-project = { $path }: the project needs a name and a state.
transfer-invalid-no-statuses = { $path }: a project needs statuses and task types.
transfer-invalid-project-parent = { $path }: the project is its own parent.
transfer-invalid-project-nesting = { $path }: sub-projects form a circle.
transfer-invalid-task-project = { $path }, line { $line }: the task belongs to another project.
transfer-invalid-task-number = { $path }, line { $line }: task number { $number } is not unique.
transfer-invalid-task-status = { $path }, line { $line }: the status or type is not one of the project's.
transfer-invalid-field = { $path }, line { $line }: the custom field { $value } is not valid: an unknown kind, a name without letters or digits, or a name or ID given twice.
transfer-invalid-field-value = { $path }, line { $line }: a value of the custom field { $value } is not one of the project's fields, or not text or a number.
transfer-invalid-task-label = { $path }, line { $line }: the label { $label } is not one of the project's.
transfer-invalid-version = { $path }, line { $line }: the version "{ $version }" is not valid (name, status, sharing or dates), or its name is used twice.
transfer-invalid-sprint = { $path }, line { $line }: the sprint "{ $sprint }" is not valid (name, state, goal or dates), its name is used twice, or a second sprint is active.
transfer-invalid-baseline = { $path }, line { $line }: the baseline "{ $baseline }" is not valid (name, who saved it, or a task's dates), or its name is used twice.
transfer-invalid-automation = { $path }, line { $line }: the automation rule "{ $rule }" is not valid (name, rank, actors or actions), or its name is used twice.
transfer-invalid-dashboard = { $path }, line { $line }: the dashboard "{ $dashboard }" is not valid (name, rank, description, actor or widgets), or its name is used twice.
transfer-invalid-title = { $path }, line { $line }: the title is empty or too long.
transfer-invalid-description-size = { $path }, line { $line }: the description is larger than 1 MB.
transfer-invalid-link-target = { $path }, line { $line }: a link points to no other task in the archive.
transfer-invalid-link-kind = { $path }, line { $line }: "{ $kind }" is not a kind of link.
transfer-invalid-task-nesting = { $path }, line { $line }: subtasks nest too deep or in a circle.
transfer-invalid-task-parent = { $path }, line { $line }: the parent task is not in the project.
transfer-invalid-comment-task = { $path }, line { $line }: the comment's task is not in the project.
transfer-invalid-comment-reply = { $path }, line { $line }: the comment answers no comment of its task.
transfer-invalid-time-task = { $path }, line { $line }: the time entry's task is not in the project.
transfer-invalid-page-project = { $path }, line { $line }: the page belongs to another project.
transfer-invalid-page-title = { $path }, line { $line }: the page's title is not valid.
transfer-invalid-page-slug = { $path }, line { $line }: the page's slug is empty or too long.
transfer-invalid-page-nesting = { $path }, line { $line }: pages nest too deep or in a circle.
transfer-invalid-two-briefs = { $path }, line { $line }: a project has one page of instructions for agents, not two.
transfer-invalid-two-homes = { $path }, line { $line }: a wiki has one home page, not two.
transfer-invalid-page-parent = { $path }, line { $line }: the parent page is not in the project.
transfer-invalid-revision-owner = { $path }, line { $line }: the revision's owner is not in the project.
transfer-invalid-revision-size = { $path }, line { $line }: the revision is larger than 1 MB.
transfer-invalid-file-owner = { $path }, line { $line }: the attachment's owner is not in the project.
transfer-invalid-file-missing = { $path }, line { $line }: the attachment's file is not in the archive.
transfer-invalid-file-name = { $path }, line { $line }: the attachment's name is empty or too long.
transfer-invalid-file-versions = { $path }, line { $line }: the file's versions don't fit: a number twice, content missing from the archive, or no current version with the file's content.
transfer-keys-taken = { $count ->
        [one] The project key { $keys } is taken in this workspace.
       *[other] The project keys { $keys } are taken in this workspace.
    }
transfer-keys-taken-hint = Give each a new key in `keys`, as from and to; a dry run lists them.
transfer-key-unknown = The archive has no project with the key { $key }.
transfer-key-invalid = "{ $key }" is not a valid project key.
transfer-write-failed = { $path } could not be written: { $error }
transfer-archive-write-failed = The archive could not be written: { $error }
transfer-stored-file-missing = The stored file { $sha256 } is missing from the workspace, so the export stopped.

## Activity and revert

activity-to-before-from = The last day is before the first.
revert-no-group = There is no such history group.
revert-already = It was already reverted.
revert-imported = It came from an imported archive.
revert-deleted-for-good = The { $entity } it changed was deleted for good.
revert-deleted = A deleted { $entity } can't be brought back by a revert.
revert-not-yet = Changes to { $entity } { $field } can't be reverted yet.
revert-changed-since = { $entity } { $field } was changed again since.
revert-app-only-setting = It changed a setting that only the person changes, in the app.
revert-proposal = It only records a decision on a proposed change, which stays as it is.

## The pipeline

op-app-only = { $op } is available in the app only.

## Values

value-day-format = "{ $text }" is not a date: expected YYYY-MM-DD, for example 2026-12-01.
value-day-not-in-calendar = { $text } is not a day in the calendar.
value-day-out-of-range = The date is outside the years 1 to 9999.
value-day-start-after-due = The start date { $start } is after the due date { $due }.
value-recurrence-interval = The interval must be 1 to { $max }.
value-recurrence-month-day = The day of the month must be 1 to 31, or -1 for the last day.
value-recurrence-week-of-month = The week of the month must be 1 to 5, or -1 for the last.
value-recurrence-month = The month must be 1 to 12.
value-recurrence-day-and-weekday = Give a day of the month or a weekday of the month, not both.
value-recurrence-parts = { $unit ->
        [day] A rule that repeats every few days can't fall on chosen weekdays, days of the month or months.
        [week] A weekly rule falls on weekdays, not on days of the month or months.
        [month] A monthly rule falls on a day of the month or a weekday of the month, not on chosen weekdays or months.
       *[other] A yearly rule falls on a day or weekday of a month, not on chosen weekdays.
    }
value-recurrence-completion-pattern = A rule that repeats from completion can't fall on chosen days.
value-recurrence-until-before-start = The rule ends on { $until }, before it starts on { $start }.
value-recurrence-count = The number of occurrences must be 1 to { $max }.
value-recurrence-text = "{ $text }" is not a rule: write, for example, every monday, every 2 weeks on mon and thu, monthly on the last fri, or 3 days after done.
value-duration-empty = Enter a duration, for example 90m, 1.5h, 1:30, 2d or 1w.
value-duration-malformed = "{ $text }" is not a duration: use for example 90m, 1.5h, 1:30, 2d, 1w or 1h 30m.
value-duration-missing-unit = "{ $text }" needs a unit: m, h, d or w (for example { $text }m or { $text }h).
value-duration-repeated-unit = "{ $text }" names the same unit twice.
value-duration-too-long = "{ $text }" is too long a duration.
value-duration-units = A working day has 1 to 24 hours and a week 1 to 7 days, not { $hours } and { $days }.
value-file-name-empty = The file name is empty.
value-file-base64 = The data is not valid Base64 (at character { $position }).
value-id-malformed = "{ $text }" is not an ID: expected 32 hexadecimal digits, optionally hyphenated.
value-id-length = An ID is 16 bytes, not { $length }.
value-key-length = A project key has { $min } to { $max } characters; "{ $key }" has { $length }.
value-key-first-letter = A project key starts with a letter A–Z; "{ $key }" does not.
value-key-character = A project key uses only the capital letters A–Z and the digits 0–9; "{ $key }" contains '{ $char }'.
value-task-key-shape = "{ $key }" is not a task key: expected a project key, a hyphen and a number, like TM-41.
value-task-number = "{ $key }" is not a task number: expected a whole number from 1.
value-not-one-of = { $what ->
        [priority] "{ $value }" is not a priority; expected one of: { $expected }.
        [status-category] "{ $value }" is not a status category; expected one of: { $expected }.
        [kind-of-actor] "{ $value }" is not a kind of actor; expected one of: { $expected }.
        [program] "{ $value }" is not a program; expected one of: { $expected }.
        [colour] "{ $value }" is not a colour; expected one of: { $expected }.
        [type-glyph] "{ $value }" is not a type glyph; expected one of: { $expected }.
        [project-icon] "{ $value }" is not a project icon; expected one of: { $expected }.
       *[other] "{ $value }" is not a valid value; expected one of: { $expected }.
    }
value-edit-empty = Edit { $index } has no text to find.
value-edit-not-found = The text of edit { $index } was not found.
value-edit-ambiguous = The text of edit { $index } occurs { $count } times; add more around it.
value-rank-malformed = "{ $text }" is not a rank: expected 1 to { $max } digits 0-9 and a-z, not all zero.
value-rank-no-room = No rank fits between "{ $lower }" and "{ $upper }"; the list needs re-spreading.
value-text-empty = { $what ->
        [title] The title is empty.
        [name] The name is empty.
        [description] The description is empty.
        [comment] The comment is empty.
        [body] The body is empty.
       *[other] The text is empty.
    }
value-text-too-long = { $what ->
        [title] The title is { $length } characters long; the limit is { $max }.
        [name] The name is { $length } characters long; the limit is { $max }.
        [description] The description is { $length } characters long; the limit is { $max }.
       *[other] The text is { $length } characters long; the limit is { $max }.
    }
value-text-too-long-bytes = { $what ->
        [description] The description is { $length } bytes long; the limit is { $max }.
        [comment] The comment is { $length } bytes long; the limit is { $max }.
        [body] The body is { $length } bytes long; the limit is { $max }.
       *[other] The text is { $length } bytes long; the limit is { $max }.
    }
value-field-kind = "{ $text }" is not a kind of field: use text, markdown, integer, decimal, date, boolean, select, multi_select or url.
value-field-query-name = The field name "{ $text }" needs at least one letter or digit.
value-field-integer = "{ $text }" is not a whole number.
value-field-number = "{ $text }" is not a number: write it with a point, for example 2.5.
value-field-date = "{ $text }" is not a date: expected YYYY-MM-DD, for example 2026-12-01.
value-field-boolean = "{ $text }" is not yes or no: use true or false.
value-field-url = "{ $text }" is not a link: it needs to start with a scheme such as https:// or mailto:.
value-field-option = "{ $text }" is not an option of { $field }: use one of { $choices }.
value-field-too-long = The value is { $length } long; the limit is { $max }.
value-field-empty = The value is empty; to remove it, clear the field.
value-page-title-reserved = A page title can't contain "{ $char }".
value-log-zero = Log at least one minute.
value-log-over-a-day = { $minutes } minutes is more than a day; log the time on each day it was done.
value-log-note-too-long = The note is { $length } characters long; the limit is { $max }.
value-reminder-too-early = A reminder can come at most { $max } days before the due date.

## Looking things up

lookup-project-not-found = There is no project "{ $project }".
lookup-project-not-found-hint = Use a project key from list_projects (`glyphkeel project list`).
lookup-status-not-found = Project { $project } has no status "{ $name }".
lookup-type-not-found = Project { $project } has no task type "{ $name }".
lookup-label-not-found = Project { $project } has no label "{ $name }".
project-archived = Project { $project } is archived, so it can't be changed.
project-archived-hint = Unarchive it first.
project-wiki-off = The wiki is switched off in project { $project }, so its pages can't be changed.
project-wiki-off-hint = Switch the wiki on in the project's settings first.
task-not-found = There is no task "{ $task }".
task-not-found-hint = Task keys look like TM-41.
task-version-changed = { $task } changed since you read it: it is at version { $version }, not { $expected }.
task-version-changed-hint = Read it again and repeat the change if it still applies.

## Placing items in order

place-one-target = Give only one of `before`, `after` and `at`.
place-bad-neighbour = An item can't be placed next to itself or next to one in another list.

## Tasks

task-get-count = Ask for 1 to { $max } tasks at once.
task-context-depth = Ask for 0 to { $max } levels of subtasks.
task-context-size = Ask for { $min } to { $max } bytes.
task-move-check-count = Check 1 to { $max } tasks at once.
project-no-statuses = Project { $project } has no statuses; add one first.
project-no-types = Project { $project } has no task types; add one first.
task-parent-other-project = { $task }'s parent must be in the same project.
task-new-parent-other-project = The new task's parent must be in the same project.
task-parent-loop = { $task } can't be a subtask of itself or of one of its own subtasks.
task-too-deep = Subtasks go at most { $max } levels deep; this would make { $levels }.
task-not-in-column = { $task } is not in the target column.
task-not-a-subtask = { $task } is not a subtask, so it has no place to change.
task-not-a-subtask-hint = Make it a subtask first: update_task with `parent`.
task-not-a-sibling = { $task } is not another subtask of the same parent.
task-subtask-where = Say where the subtask goes.
task-subtask-where-hint = Pass `before` or `after` with another subtask's key, or `at`.
field-given-and-cleared = { $field } is both given and cleared.
task-description-and-edits = Give either a new description or edits to it, not both.
task-base-revision-alone = base_revision goes with a new description.
task-description-conflict = Someone changed the same lines of the description since your base revision. The description stays as they left it; your text was kept as conflict copy { $copy }.
task-progress-range = Progress is 0 to 100.
task-open-subtasks = { $count ->
        [one] { $task } still has one open subtask.
       *[other] { $task } still has { $count } open subtasks.
    }
task-still-blocked = { $task } is still blocked by { $blockers }.
task-still-blocked-outside = { $task } is still blocked by a task outside the project you work in.
task-open-duplicates = { $count ->
        [one] { $task } is closed; its duplicate { $duplicates } is still open. Move it with close_duplicates to close it too.
       *[other] { $task } is closed; its duplicates { $duplicates } are still open. Move it with close_duplicates to close them too.
    }
task-label-left-off = Label "{ $label }" doesn't exist in { $project } and was left off.
task-status-fallback = Status "{ $status }" doesn't exist in { $project }; the tasks that had it are in "{ $target }" now.
task-type-fallback = Type "{ $type }" doesn't exist in { $project }; the tasks that had it are of type "{ $target }" now.
storage-task-no-project = A task needs a project.
storage-task-no-number = A task needs a number.

## Projects

project-parent-or-top = Give either `parent` or `top_level`.
place-say-where = Say where: `before`, `after` or `at`.
project-key-taken = The key { $key } is already used by a project, now or before.
project-key-taken-hint = Choose another key; old keys stay reserved so links keep working.
project-key-unavailable = The key { $key } can't be used here.
project-key-unavailable-hint = Choose another key.
project-parent-last-level = Projects go at most { $max } levels deep; { $project } is already on the last level.
project-parent-loop = { $project } can't go under itself or one of its own sub-projects.
project-move-too-deep = Projects go at most { $max } levels deep; under { $parent } { $project } would need { $levels }.
project-not-a-sibling = { $sibling } is not a sibling of { $project } at its new place.
project-inside-archived = { $project } is inside an archived project; unarchive that one instead.
project-name-taken = Project { $project } already has "{ $name }".

## Statuses, task types and labels

status-wip-limit = A WIP limit is 1 or more.
status-wip-min = A WIP minimum is 1 or more.
status-wip-min-above-limit = The WIP minimum ({ $min }) can't be above the WIP limit ({ $limit }).
status-needs-name = A new status needs a name.
status-last-one = A project needs at least one status.
status-delete-move-to = { $count ->
        [one] "{ $status }" has one task; say which status it moves to.
       *[other] "{ $status }" has { $count } tasks; say which status they move to.
    }
status-move-to-same = The tasks must move to another status.
type-needs-name = A new task type needs a name.
type-delete-default = "{ $type }" is the default type; make another type the default first.
type-delete-move-to = Say which type the tasks get.
type-move-to-same = The tasks must get another type.
label-needs-name = A new label needs a name.

## Bulk changes

bulk-set-and-shift = Give { $field } or a shift of it, not both.
bulk-date-invalid = "{ $text }" is not a date. Write 2026-12-31, or today, fri, next mon, +3d.
bulk-shift-invalid = "{ $text }" is not a shift. Write +2d, -1w, +1m or +1y.
bulk-keys-or-query = Give the tasks' keys or a query.
bulk-keys-and-query = Give keys or a query, not both.
bulk-no-changes = Say what to change.
bulk-too-many = A bulk change can take at most { $max } tasks; this one has { $count }.
bulk-too-many-hint = Narrow the query, or make the change in parts.
bulk-expected-count = Pass expected_count, the count from the preview, to make the change.
bulk-count-changed = { $expected ->
        [one] The change was previewed for one task, but the count is now { $count }.
       *[other] The change was previewed for { $expected } tasks, but the count is now { $count }.
    }
bulk-count-changed-hint = Preview the change again and check the tasks.

## Claims

claim-override-needs-full = Overriding { $agent }'s claim on { $task } needs the full profile.
claim-taken = { $task } is claimed by { $agent } until { $until }.
claim-taken-hint = Pick another task, wait for the claim to end, or ask the person.
claim-person = Only agent sessions claim tasks; the person is never blocked by claims.
claim-status-or-keep = Give either `status` or `keep_status`.
claim-lease-range = A claim lasts 1 to { $max } minutes.

## Links

link-task-gone = One of the linked tasks is gone, so the link can't come back.
link-to-itself = A task can't be linked to itself.
link-to-subtask = { $task } and { $other } are a task and its own subtask; they can't be linked.
link-loop = This link would make a loop of tasks blocking each other.
link-lag-blocks-only = Only a blocks link takes a lag.
link-lag-range = A lag is 0 to { $max } days.
link-not-a-subtask = { $task } is not a subtask of the other task.
link-not-found = There is no such link between { $task } and { $other }.
link-not-found-hint = get_task with include ["links"] lists a task's links.

## Boards and views

board-column-not-found = The board of { $project } has no column "{ $column }".
board-hide-done-range = Use 0 to { $max } days.
board-card-field = Cards can't show "{ $field }".
board-colour-rules-max = A board can have at most { $max } colour rules.
board-colour-rule-empty = A colour rule needs a query.
board-card-custom-field = { $project } has no custom field "{ $field }" to show on cards.
board-lane-field-needed = Swimlanes by a custom field need `lane_field`: one of the project's select fields.
board-lane-field-unknown = { $project } has no select field "{ $field }" to group swimlanes by.
view-field-name = Each entry is a field name of 1 to { $max } characters.
list-layout-columns = A list layout names at most { $max } columns.
list-layout-width = A column is { $min } to { $max } pixels wide.
list-layout-grouping = Groups can be folded only for status, priority, label, parent, due week or project.
list-layout-collapsed = A list keeps at most { $max } folded groups per grouping, each name at most { $length } characters long.
view-name-taken = There is already a view named "{ $view }".
view-name-taken-hint = Choose another name, or change that view.
view-not-found = There is no view "{ $view }".
view-not-found-hint = Name a view of the project given with `project`, or use its ID.
view-name-ambiguous = Several views are named "{ $view }", for different screens.
view-name-ambiguous-hint = Use the view's ID from view.list.
view-across-project = A view of the board across projects belongs to the whole workspace: leave out `project`.
view-folder-across-only = Only a view of the board across projects, or of the workspace's Gantt chart, keeps to a folder.
view-projects-timeline-only = Only a view of the workspace's Gantt chart keeps to chosen projects.
view-across-lanes = The board across projects can't group its swimlanes by "{ $lanes }".
board-across-lanes-field = The board across projects can't group swimlanes by a custom field: projects have their own fields.
board-across-view-kind = "{ $view }" is not a view of the board across projects.

## Versions

version-not-found = There is no version "{ $version }".
version-not-found-hint = Name a version of the project given with `project`, or use its ID; version.list lists them.
version-not-for-project = Tasks of { $project } can't be planned for a version "{ $version }": it is not one of the project's versions or one shared with it.
version-name-ambiguous = Several projects have a version named "{ $version }".
version-name-ambiguous-hint = Give the project with `project`, or use the version's ID.
version-name-taken = The project already has a version named "{ $version }".
version-name-taken-hint = Choose another name, or change that version.
version-not-open = { $status ->
        [locked] Version "{ $version }" is locked, so no tasks can be added to it.
       *[closed] Version "{ $version }" is closed, so no tasks can be added to it.
    }
version-not-open-hint = Choose an open version, or open this one again first.
version-description-long = A version's description is at most { $max } characters.
version-dates-order = A version's start date can't be after its due date.
version-move-needs-close = Open tasks can only be moved on when the version is closed: give status closed too.
version-move-to-itself = Choose another version to move the open tasks to.
version-move-not-shared = { $task } can't be planned for the chosen version, because that version isn't shared with its project.
task-version-left-off = Version "{ $version }" isn't available in { $project } and was taken off.

## Sprints

sprint-not-found = There is no sprint "{ $sprint }".
sprint-not-found-hint = Name a sprint of the project given with `project`, or use its ID; sprint.list lists them.
sprint-name-ambiguous = Several projects have a sprint named "{ $sprint }".
sprint-name-ambiguous-hint = Give the project with `project`, or use the sprint's ID.
sprint-active-needs-project = Give the project with `project` to name its active sprint.
sprint-none-active = The project has no active sprint.
sprint-none-active-hint = Start a planned sprint first, or name a sprint.
sprint-name-taken = The project already has a sprint named "{ $sprint }".
sprint-name-taken-hint = Choose another name, or change that sprint.
sprint-name-reserved = A sprint can't be named "{ $name }": the word has a meaning of its own in queries.
sprint-goal-long = A sprint's goal is at most { $max } characters.
sprint-dates-order = A sprint's start date can't be after its end date.
sprint-closed = Sprint "{ $sprint }" is completed, so no tasks can be added to it.
sprint-closed-hint = Choose a planned or active sprint.
sprint-other-project = Sprint "{ $sprint }" isn't one of { $project }'s sprints; a task can only be in a sprint of its own project.
sprint-task-other-project = { $task } isn't a task of { $project }; a sprint only takes tasks of its own project.
sprint-too-many-tasks = At most { $max } tasks at a time.
sprint-no-tasks = Name at least one task.
sprint-already-active = Sprint "{ $sprint }" is already active; a project has one active sprint at a time.
sprint-already-active-hint = Complete the active sprint first.
sprint-start-not-planned = { $state ->
        [active] Sprint "{ $sprint }" has already started.
       *[closed] Sprint "{ $sprint }" is completed and can't be started again.
    }
sprint-complete-not-active = { $state ->
        [planned] Sprint "{ $sprint }" hasn't started yet, so it can't be completed.
       *[closed] Sprint "{ $sprint }" is already completed.
    }
sprint-move-to-itself = Choose another sprint to move the open tasks to, or the backlog.
sprint-move-not-planned = { $state ->
        [active] Sprint "{ $sprint }" is active; open tasks can only move to a planned sprint or the backlog.
       *[closed] Sprint "{ $sprint }" is completed; open tasks can only move to a planned sprint or the backlog.
    }
sprint-delete-active = Sprint "{ $sprint }" is active, so it can't be deleted.
sprint-delete-active-hint = Complete it first; its open tasks can go back to the backlog.
sprint-burndown-not-started = Sprint "{ $sprint }" hasn't started yet, so it has no burndown.
task-sprint-left-off = The task left sprint "{ $sprint }", because sprints belong to one project and it moved to { $project }.

## Stored data that can't be read

storage-link-broken = A recorded link is broken.
storage-copy-not-made = The copy was not made.
storage-value-type = A recorded value has the wrong type.
storage-unknown-field = { $entity }.{ $field } is not a recorded field.
storage-status-id = A status ID is broken.
storage-task-id = A task ID is broken.

## Storage

storage-busy = The workspace is busy: another program kept it locked; try again.
storage-busy-hint = Another program is writing to the workspace; try again in a moment.
storage-upgraded = The workspace was upgraded to schema version { $found } while this program (schema version { $expected }) was running; restart it.
storage-upgraded-hint = Restart the program; a newer version is now needed.
storage-replaced = The workspace was restored from a backup while this program was running; restart it.
storage-replaced-hint = Restart the program; the workspace was restored from a backup.
storage-too-new = The workspace has schema version { $found }, but this program supports only up to { $supported }; install a newer Glyphkeel.
storage-too-new-hint = Install the Glyphkeel version that made this workspace, or a newer one.
storage-needs-upgrade = The workspace has schema version { $found } and must be upgraded to { $current } first.
storage-needs-upgrade-hint = Open the app once to upgrade this workspace, or run `glyphkeel migrate`.
storage-invalid-name = "{ $name }" cannot be a workspace name: use letters, digits, spaces, '-' or '_', at most 64 characters.
storage-not-a-workspace = { $path } is not a Glyphkeel workspace database.
storage-no-wal = { $path } is on a file system that does not support the write-ahead log; use a local disk.
storage-no-data-dir = There is no data folder to find the workspace in: no home folder is set.
storage-closed = The workspace is closed.
storage-migration = Upgrading the workspace to schema version { $version } failed: { $error }
storage-corrupt = The workspace database holds invalid data: { $error }
storage-io = { $path } could not be used: { $error }
storage-sqlite = Database error: { $error }
storage-json = Data could not be read or written as JSON: { $error }
storage-passphrase-required = { $path } is encrypted: it needs its passphrase.
storage-passphrase-required-hint = Enter the passphrase, or set it in the environment variable GLYPHKEEL_PASSPHRASE.
storage-passphrase-wrong = The passphrase does not open { $path }.
storage-passphrase-wrong-hint = Check the passphrase and try again.
storage-encryption-unavailable = This build of Glyphkeel cannot open or make encrypted workspaces.
storage-in-use = Another program has { $path } open.
storage-in-use-hint = Close the other Glyphkeel windows, commands and agent servers on this workspace, then try again.
encryption-not-encrypted = The workspace is not encrypted.
encryption-backups-left-plain = { $count ->
        [one] One backup could not be encrypted and stays readable without the passphrase.
       *[other] { $count } backups could not be encrypted and stay readable without the passphrase.
    }
encryption-files-failed = The attached files could not be converted: { $error }
encryption-files-left = { $count ->
        [one] One attached file could not be converted and was left as it was. It is damaged, or no known key opens it.
       *[other] { $count } attached files could not be converted and were left as they were. They are damaged, or no known key opens them.
    }

## The engine

engine-app-open = Another Glyphkeel app already has this workspace open.
engine-app-open-hint = Switch to the open window.
engine-workspace-renaming = This workspace is being renamed.
engine-workspace-renaming-hint = Try again in a moment, under its new name.
scope-project-not-found = The project "{ $project }" that this caller is limited to doesn't exist.
scope-project-not-found-hint = Start the agent server with the key of an existing project, or without a project.
scope-outside = The change reaches outside the project { $project }, which this caller is limited to.
scope-outside-hint = Only { $project } and its sub-projects can be changed; ask the person to make this change.
engine-upgrade-failed-restored = Upgrading the workspace failed, so it was put back as it was before, from the backup "{ $name }": { $error }
engine-upgrade-failed-restored-hint = Your data is unchanged. Keep using the older Glyphkeel version and report the problem.
engine-upgrade-failed-not-restored = Upgrading the workspace failed, and it could not be put back from the backup "{ $name }": { $error }
engine-upgrade-failed-not-restored-hint = Don't open the workspace again; restore the backup "{ $name }" from the backups folder.
engine-no-operation = There is no operation "{ $op }".
engine-input-unencodable = The input could not be encoded: { $error }.
engine-result-unreadable = The result of { $op } could not be read: { $error }.
engine-upgraded-meanwhile = A newer Glyphkeel upgraded this workspace while this program was running.
engine-restart-hint = Restart the program.
engine-profile-refused = Your profile ({ $profile }) doesn't allow { $safety } operations such as { $op }.
engine-profile-raise-hint = Ask the person to start the agent server with a higher --profile.
engine-profile-capped-hint = The workspace setting "most an agent may do" doesn't allow it; ask the person.
engine-not-confirmed = { $op } can't be undone and was not confirmed.
engine-not-confirmed-hint = Confirm it in the dialog, or pass --yes on the command line.

## Undo, redo and revert

history-nothing-to-undo = Nothing to undo.
history-nothing-to-redo = Nothing to redo.
history-undo-blocked = Can't undo: { $reason }
history-redo-blocked = Can't redo: { $reason }
history-revert-no-group = The revert recorded no history group.

## Input

input-invalid = Invalid input: { $reason }.
input-invalid-at = Invalid input at `{ $path }`: { $reason }.
input-schema-hint = See the operation's input schema.
input-result-unwritable = The result could not be written as JSON: { $error }.
input-not-an-id = "{ $text }" is not an ID.
input-id-hint = IDs look like 0193b2a4-5c6d-7e8f-9a0b-1c2d3e4f5a6b.
input-limit = limit must be from 1 to { $max }.
input-cursor-unknown = The cursor is not one this list gave.

## Custom fields

field-not-found = There is no custom field "{ $name }" here.
field-name-taken = The custom field "{ $name }" would clash with "{ $other }": names must differ, ignoring case and punctuation.
field-kind-clash = Another project has a custom field "{ $name }" of kind { $other_kind }; a field of that name must be { $other_kind } too, not { $kind }.
field-options-not-allowed = A field of kind { $kind } has no options; only select and multi_select fields do.
field-needs-options = A select field needs at least one option.
field-options-max = A field has at most { $max } options.
field-option-twice = The option "{ $option }" is listed twice.
field-option-unknown = "{ $option }" is not an option of the field: it has { $choices }.
field-count-differs = { $count ->
        [one] "{ $field }" has a value on one task, not { $expected }; nothing was deleted.
       *[other] "{ $field }" has a value on { $count } tasks, not { $expected }; nothing was deleted.
    }
field-value-shape = Give { $field } a string, a number or true/false.
field-one-value = { $field } takes one value, not a list.
field-given-twice = { $field } is given twice.
field-not-for-type = { $field } is shown only for tasks of the types { $types }, not { $type }.
field-required = { $field } is required; give it a value.
field-left-off = The custom field "{ $field }" doesn't exist in { $project }; its value was left off.
task-move-fields-without-project = Custom field values go with a move to another project; to change them in place, edit the task.
task-move-changes-with-project = A move to another project can't change the task's fields as well; move it first, then change them.
field-required-after-change = { $task } needs a value for { $field }, which { $project } requires for tasks of the type { $type }.
field-required-after-change-hint = { $more ->
        [0] Give it a value in the same change, or give the field a default in the project's settings.
        [one] Give it and one more required field a value in the same change, or give the fields defaults in the project's settings.
       *[other] Give it and { $more } more required fields a value in the same change, or give the fields defaults in the project's settings.
    }

## Time zones

time-zone-unknown = "{ $name }" is not a known time zone.
time-zone-unknown-hint = Use "system" or an IANA name such as "Europe/Berlin".

## History

history-revert-what = Name the history groups or the session to revert.
history-revert-what-hint = Pass `groups` (from get_activity) or `session`.
history-no-session = You have no agent session.
history-task-holds-subtasks = The task now holds subtasks, so its creation can't be reverted.
history-project-holds-items = The project now holds tasks or sub-projects, so its creation can't be reverted.
history-deleted-not-recreated = A deleted { $entity } can't be created again by a revert.
history-in-use = { $count ->
        [one] The { $entity } is in use by one task, so its creation can't be reverted.
       *[other] The { $entity } is in use by { $count } tasks, so its creation can't be reverted.
    }

## Descriptions, revisions and checklists

description-item-gone = The item is gone.
description-task-or-project = Name either a task or a project.
wiki-export-what = Name a page to export, or a project to export its whole wiki.
# The link to the list of pages at the top of an exported web page.
wiki-export-contents = Contents
# The accessible name of the row of links above an exported web page's title.
wiki-export-trail = Pages above this one
# Lines a wiki macro shows in an exported web page in place of its result.
wiki-macro-toc-empty = This page has no headings yet.
wiki-macro-children-empty = This page has no subpages.
wiki-macro-include-missing = There is no page “{ $page }” to include.
wiki-macro-include-loop = “{ $page }” is not included again inside itself.
wiki-macro-include-too-deep = “{ $page }” is not included: pages are included at most { $max } levels deep.
wiki-macro-include-too-many = “{ $page }” is not included: a page includes at most { $max } pages.
wiki-macro-tasks-empty = No tasks match.
wiki-macro-tasks-more = { $count ->
        [one] One more task matches.
       *[other] { $count } more tasks match.
    }
wiki-macro-tasks-error = The task list can't be shown: { $error }
wiki-macro-tasks-unreadable = The tasks couldn't be read.
wiki-import-nothing = The folder holds no Markdown files (`.md`).
wiki-import-not-text = { $path } is not text in UTF-8.
wiki-import-too-many = The folder makes { $count } pages; one import makes at most { $max }.
wiki-import-too-deep = { $path } is nested too deep: pages nest at most { $max } levels.
wiki-template-and-body = Give either a text or a template to start from, not both.
wiki-template-not-found = There is no page or template “{ $page }” to start from.

## The templates for new wiki pages that come with the program. Their text
## is Markdown, one block per line; a line holding only { "" } is a blank
## line. $date, $title, $project and $version are placeholders the new page
## fills in: keep them, anywhere in the text.

wiki-template-meeting-notes = Meeting notes
wiki-template-meeting-notes-body = { $date } · { $project }
    { "" }
    ## Attendees
    { "" }
    - Name
    { "" }
    ## Agenda
    { "" }
    1. Topic
    { "" }
    ## Notes
    { "" }
    ## Decisions
    { "" }
    ## Action items
    { "" }
    - [ ] What, who, by when
wiki-template-decision = Decision
wiki-template-decision-body = - Date: { $date }
    - Status: proposed
    - Version: { $version }
    { "" }
    ## Context
    { "" }
    What is the question, and why does it need an answer now?
    { "" }
    ## Options
    { "" }
    1. First option: what speaks for it and against it.
    { "" }
    ## Decision
    { "" }
    What was decided, and why.
    { "" }
    ## Consequences
    { "" }
    What becomes easier or harder because of it.
wiki-template-runbook = Runbook
wiki-template-runbook-body = Last checked: { $date }
    { "" }
    ## Purpose
    { "" }
    What this runbook is for, and when to use it.
    { "" }
    ## Before you start
    { "" }
    - [ ] Access and tools you need
    { "" }
    ## Steps
    { "" }
    1. First step
    { "" }
    ## Check that it worked
    { "" }
    ## If something goes wrong
    { "" }
    ## Who to ask
wiki-template-retro = Retrospective
wiki-template-retro-body = { $date } · { $project } · { $version }
    { "" }
    ## What went well
    { "" }
    - 
    { "" }
    ## What could go better
    { "" }
    - 
    { "" }
    ## What we learned
    { "" }
    - 
    { "" }
    ## Actions
    { "" }
    - [ ] What, who, by when
wiki-brief-agents = Agents can't choose or change the page that briefs them.
wiki-brief-agents-hint = Ask the person to mark the page in the app or with `glyphkeel wiki put`.
checklist-one-owner = Name one of a task (key), a comment or a wiki page.
task-project-gone = The task's project is gone.
revision-not-found-page-hint = Read the page again; its revision is the one to pass.
revision-not-found-task-hint = Read the task again; its description_revision is the one to pass.
revision-no-such = There is no revision "{ $revision }".
revision-unreadable = A recorded revision is unreadable.
revision-gone = The recorded revision of the description is gone.
edit-empty = The text to replace is empty.
edit-not-in-page = This text is not in the page (edits apply in order).
edit-not-in-description = This text is not in the description (edits apply in order).
edit-ambiguous-page = This text occurs { $count } times in the page; include more around it.
edit-ambiguous-description = This text occurs { $count } times in the description; include more around it.
edit-page-hint = Read the page again; nothing was changed.
edit-task-hint = Read the task again; nothing was changed.
conflict-not-a-copy = That revision is not a conflict copy.
conflict-resolved-already = That conflict copy was resolved already.
conflict-read-task-hint = Read the task again.
conflict-page-changed = The page changed again since you read it; nothing was resolved.
conflict-description-changed = The description changed again since you read it; nothing was resolved.
conflict-changed-hint = Read the description again and resolve the copy against it.
conflict-use-text-needs-text = use_text needs the text to save.
render-one-source = Give exactly one of source, task, comment, project and revision, or a page alone or with a source or revision.
render-count = Render 1 to { $max } texts at once.
checklist-changed = The checklist changed; please tick it again. Item { $number } reads "{ $actual }", not "{ $expected }".
checklist-changed-hint = Read the checklist again (get_task or get_wiki_page with include ["checklist"]).
checklist-item-needs-text = An item needs text.
checklist-no-item = { $count ->
        [one] There is no item { $number }; the checklist has one.
       *[other] There is no item { $number }; the checklist has { $count }.
    }
checklist-inside-removed = An item can't be added inside an item that is removed.
checklist-nothing-to-change = Nothing to change: give toggle, add or remove.

## Comments

comment-not-found = There is no comment "{ $comment }".
comment-not-found-hint = Comment IDs are listed by get_task with include ["comments"].
comment-task-gone = The comment's task is gone.
comment-not-on-task = There is no comment "{ $comment }" on this task.
comment-reply-other-task = An answer must be on the same task as the comment it answers.
comment-gone = The comment is gone.
comment-version = The comment changed since you read it: it has version { $version }, not { $expected }.
comment-version-hint = Read the comment again and repeat the change.

## Wiki pages

wiki-list-hint = List the pages with list_wiki_pages (`glyphkeel wiki list`).
wiki-project-gone = The page's project is gone.
wiki-no-place = No place was found for the page.
wiki-parent-and-clear = Give parent or clear it, not both.
wiki-parent-and-top = Give a parent page or move the page to the top, not both.
wiki-move-nowhere = Say where the page goes: a parent page, the top, or a place among its siblings.
wiki-page-gone = The page is gone.
wiki-holds-pages = The page now holds other pages, so its creation can't be reverted.

## Task queries

query-task-limit = Ask for 1 to { $max } tasks at once.
list-cursor-hint = Pass the next_cursor of the page before, or leave it out.

## Proposals

proposal-pending = The change was not made yet: it waits for the person's approval as proposal { $id }.
proposal-pending-hint = Don't send it again. get_proposals shows whether the person approved or rejected it, and why; subscribe to glyphkeel://proposals to hear when it is decided.
proposal-not-found = There is no proposal { $id }.
proposal-no-own-session = Only an agent has a current session.
proposal-too-many = This session already has { $max } proposals waiting for the person.
proposal-too-many-hint = Wait until the person has decided on some of them.
proposal-decided = Proposal { $id } is no longer waiting: it is { $status }.
proposal-being-decided = Proposal { $id } is being approved right now, by this or another program.
proposal-being-decided-hint = Wait, then look at it again. If it stays so, the program that approved it stopped; see the activity log for whether it ran, then reject it to set it aside.
proposal-expired = Proposal { $id } expired before anyone decided on it.
proposal-stale = { $count ->
        [one] Since proposal { $id } was made, one field it changes was changed again.
       *[other] Since proposal { $id } was made, { $count } fields it changes were changed again.
    }
proposal-stale-hint = Look at the conflicts, then approve it anyway or reject it.
proposal-ids-or-session = Name the proposals by ID, or give a session, not both.
proposal-none-waiting = No proposal waits for a decision there.
proposal-reason-too-long = A reason is at most { $max } characters long.
proposal-read-only-mode = Read-only agents propose every change or none: use off or all_writes.

## Settings

settings-given-and-cleared = { $name } is both given and cleared.
settings-person-only = Only the person changes { $name }, in the app's Preferences or on the command line.
settings-not-a-time = "{ $time }" is not a time of day; write it as HH:MM, for example 09:00.
settings-out-of-range = { $field } must be from { $min } to { $max }; got { $value }.

## Attached files

file-no-thumbnail = { $name } has no thumbnail: { $error }.
file-no-thumbnail-hint = Thumbnails are made for PNG, JPEG, GIF and WebP images.
file-not-found = There is no attached file "{ $file }".
file-not-found-hint = Attachment IDs are listed by get_task and get_wiki_page with include ["files"].
file-task-gone = The file's task is gone.
file-unreadable = The stored file can't be read: { $error }.
file-image-too-large = The image is larger than { $max } MB, so its content is not returned.
file-not-text-or-image = This file is neither text nor an image; only its details are returned.
file-too-large = The file is { $size } MB; files can be at most { $max } MB.
file-too-large-hint = The limit is the workspace setting file_max_mb.
file-attach-to-what = Name one of the `task`, the `comment` or the wiki `page` to attach the file to.
file-project-for-page = `project` names the project of a wiki `page`; leave it out for a task or a comment.
agent-path-name = "{ $path }" in `{ $field }` is not a file name or path agents may use.
agent-path-parent = "{ $path }" in `{ $field }` goes up a folder with "..", which agents may not do.
agent-path-hidden = "{ $path }" in `{ $field }` names a hidden file or folder, which agents may not use.
agent-path-outside = "{ $path }" in `{ $field }` is outside the folders agents may use.
agent-path-link = "{ $path }" in `{ $field }` leads through a link to a place outside the folders agents may use.
agent-path-missing = "{ $path }" in `{ $field }` can't be found in the folders agents may use: { $error }.
agent-path-hint = Agents may use the files in these folders: { $folders }. A plain file name means the workspace's exports folder ({ $exports }). Only the person can add folders, in Preferences › Agents & CLI.
file-path-unreadable = Can't read "{ $path }": { $error }.
file-path-not-a-file = "{ $path }" is not a file.
file-path-or-data = Give either `path` or `data_base64` (with `name`).
file-data-needs-name = A file given as `data_base64` needs a `name`.
file-not-stored = The file can't be stored: { $error }.
file-task-or-comment = Name the task, the comment or the wiki page.
file-content-gone = The file's content is no longer stored, so it can't come back.
file-version-not-found = The file has no version { $version } outside the trash.
file-version-not-found-hint = The file's versions are listed by file.versions, or by read_attachment for a file with more than one.
file-version-delete-current = Version { $version } is the current version, so it can't be deleted.
file-version-delete-current-hint = Restore another version first, or delete the whole file.
file-version-current = The current version of a file can't go to the trash.
file-version-gone = That version of the file is no longer there.
file-cover-other-task = "{ $file }" isn't attached to this task itself, so it can't be its cover.
file-cover-not-image = A cover must be a PNG, JPEG, GIF or WebP image, not { $mime }.

## Time entries and the timer

work-kind-not-found = There is no kind of work "{ $kind }".
work-kind-not-found-hint = Kinds of work: { $choices }.
work-kind-not-found-none = The workspace has no kinds of work yet; work_kind.create adds one.
work-kind-name-taken = There is already a kind of work named "{ $kind }".
work-kind-name-taken-hint = Choose another name, or change that kind of work.
work-kind-archived = The kind of work "{ $kind }" is archived.
work-kind-archived-hint = Choose another one, or offer it again with work_kind.update and archived false.
work-kind-in-use = { $count ->
        [one] The kind of work "{ $kind }" is used by one time entry or the timer.
       *[other] The kind of work "{ $kind }" is used by { $count } time entries or the timer.
    }
work-kind-in-use-hint = Archive it instead: it stays on those entries and is no longer offered.
work-kind-gone = The kind of work no longer exists.
time-entry-not-found = There is no time entry "{ $entry }".
time-entry-not-found-hint = Entry IDs are listed by get_task with include ["time"].
time-entry-version = The time entry changed since you read it: it has version { $version }, not { $expected }.
time-entry-version-hint = Read the entry again and repeat the change.
storage-field-unreadable = A recorded { $field } can't be read.
time-report-too-long = A report covers at most { $max } days.
time-report-no-person = Name a person: me, agent, or a name.
flow-report-too-many-periods = A report has at most { $max } periods; choose a shorter range or longer periods.
flow-report-no-actor = Name who did it: me, agent, or a name.
flow-report-unknown-type = No project has a task type named "{ $name }".
flow-report-unknown-label = No project has a label named "{ $name }".
flow-report-unknown-version = No project has a version named "{ $name }".
timer-unreadable = A recorded timer can't be read.
timer-task-trashed = The timer's task is in the trash.
timer-task-trashed-hint = Stop the timer with `discard` to throw its time away.
timer-too-short = The timer ran for under half a minute, so nothing was logged.
timer-too-long = The timer ran for { $duration }, more than a day.
timer-too-long-hint = Stop it with `duration` set to the time worked, or with `discard`.
timer-none = No timer is running or paused.
timer-none-hint = Start one on a task with timer.start (`glyphkeel timer start KEY`).

## Reminders

reminder-unreadable = A recorded reminder can't be read.
reminder-time-with-at = `time` goes with `days_before_due`; put the time into `at`.
reminder-not-a-moment = "{ $text }" is not a moment.
reminder-moment-hint = Write it as 2026-11-24 09:00 (local time) or in RFC 3339.
reminder-not-a-time = "{ $time }" is not a time of day; write it as HH:MM.
reminder-at-or-days = Give either `at` or `days_before_due`.
reminder-at-or-days-hint = To remove the reminder, use reminder.clear.
reminder-ack-count = Acknowledge 1 to { $max } reminders at once.

## The digest

digest-not-a-moment = "{ $text }" is neither a moment nor a day.
digest-moment-hint = Write a moment as 2026-11-24 09:00 (local time) or in RFC 3339, or a day such as yesterday, -3d or 2026-11-20.

## Export and import

transfer-store-entry-failed = Can't store { $path }: { $error }.
transfer-store-files-failed = Can't store the archive's files: { $error }.

## Importing a CSV file

csv-unreadable = The CSV file could not be read: { $detail }
csv-not-a-file = This is not a file.
csv-too-large = The CSV file is larger than { $max } MB.
csv-bad-encoding = The file is not valid { $encoding } text (at byte { $offset }). Choose another encoding.
csv-binary = The file holds NUL characters: it is not a text file, or its encoding is wrong.
csv-empty = The file has no header row.
csv-unterminated = A quoted field that begins on line { $line } never ends.
csv-field-too-long = A field on line { $line } is longer than { $max } KB.
csv-too-many-columns = Line { $line } has more than { $max } fields.
csv-too-many-rows = The file has more than { $max } rows; import it in parts.
csv-bad-header = A column name is longer than { $max } characters or holds control characters.
csv-format-one-character = The separator and the quote are each one character, not "{ $text }".
csv-format-same-character = The separator and the quote must differ.
csv-unknown-column = The file has no column named "{ $column }".
csv-unknown-target = "{ $target }" is not a place a column can go.
csv-unknown-field = { $project } has no custom field "{ $field }".
csv-rows-have-errors = { $count ->
        [one] One row has errors; nothing was imported.
       *[other] { $count } rows have errors; nothing was imported.
    }
csv-rows-have-errors-hint = Fix the rows, change the mapping, or import with the rows that have errors left out.
csv-row-no-title = The row has no title.
csv-row-control = The column { $column } holds control characters.
csv-row-extra-fields = { $count ->
        [one] The row has one field more than the header row; it is left out.
       *[other] The row has { $count } fields more than the header row; they are left out.
    }
csv-row-unknown-priority = "{ $value }" is not a known priority; the task gets none.
csv-row-bad-date = "{ $value }" is not a date; it is left out.
csv-row-bad-duration = "{ $value }" is not a duration; it is left out.
csv-row-bad-relation = "{ $value }" is not a link this program knows; it is left out.
csv-row-start-after-due = The start date { $start } is after the due date { $due }; the start date is left out.
csv-row-unknown-status = { $project } has no status "{ $value }".
csv-row-unknown-type = { $project } has no task type "{ $value }".
csv-row-unknown-label = { $project } has no label "{ $value }".
csv-row-unknown-sprint = { $project } has no sprint "{ $value }"; the task is in none.
csv-row-parent-not-found = The parent "{ $value }" is neither a row of the file nor a task here; the task stays at the top.
csv-row-link-not-found = The linked task "{ $value }" is neither a row of the file nor a task here; the link is left out.
csv-row-duplicate-key = The key "{ $value }" is also the key of the row on line { $line }; references go to that row.
csv-preset-not-found = There is no CSV import preset named "{ $name }".
csv-preset-name = A preset's name is 1 to { $max } characters, on one line.
csv-preset-built-in = "{ $name }" is a built-in preset and can't be changed.

## Importing from other tools

import-unreadable = The file can't be read: { $detail }
import-not-a-file = The path names no file.
import-too-large = The file is larger than { $max } MB.
import-not-utf8 = The file is not UTF-8 text (at byte { $offset }).
import-bad-json = The file is not the JSON this import reads (line { $line }): { $detail }
import-bad-zip = The file is no ZIP archive this import reads: { $detail }
import-zip-too-many = The archive holds more than { $max } files.
import-zip-too-large = The archive's files are larger than { $max } MB together.
import-too-many-items = { $max ->
        [one] An import takes at most one item.
       *[other] An import takes at most { $max } items.
    }
import-no-file = Name the exported file to import.
import-path-and-text = Give either a file or the text, not both.
import-text-markdown-only = Only a Markdown import takes pasted text.
import-write-back-files = Only a Markdown import of files can write the keys back.
import-project-and-new-key = Give either a project to import into or a key for a new one, not both.
import-trello-not-a-board = The file has no lists and no cards: it is no Trello board export.
import-todoist-no-projects = The archive holds no CSV file of a Todoist project.
import-todoist-columns = The file has no TYPE and CONTENT columns: it is no Todoist export.
import-todoist-note-without-task = The note on line { $line } of { $file } comes before any task; it is left out.
import-markdown-too-many-files = The folder holds more than { $max } Markdown files.
import-write-back-failed = The keys couldn't be written back into the file: { $detail }
import-item-archived = Archived; it is left out.
import-item-pull-request = A pull request; it is left out.
import-item-already-imported = It starts with the key of a task here, so it was imported before; it is left out.
import-item-no-title = The item has no title; it is left out.
import-item-unread-date = "{ $value }" is no date this program reads; it is kept in the description.
import-item-unread-recurrence = "{ $value }" is no repeat this program reads; it is kept in the description.
import-source-line = { $file }, line { $line }
import-comment-by-on = { $author } wrote on { $date }:
import-comment-by = { $author } wrote:
import-comment-on = Written on { $date }:
import-attachments-heading = Attachments
import-github-link = GitHub issue #{ $number }
import-original-date = Due date in the other tool: { $value }
import-original-repeat = Repeats in the other tool: { $value }
import-markdown-project = Notes
csv-preset-too-many = A workspace keeps at most { $max } presets.
csv-preset-too-many-columns = A preset maps at most { $max } columns.

## Thumbnails (reasons inside file-no-thumbnail)

thumb-unsupported = no thumbnails are made for { $mime }
thumb-too-large = the image is too large ({ $width } × { $height } pixels)
thumb-not-cached = the thumbnail can't be cached: { $error }
thumb-unreadable = the stored file can't be read: { $error }

## Drafts

draft-title-long = A draft's title is at most { $max } characters.

## The workspaces in the data folder

workspace-exists = There is already a workspace called "{ $name }".
workspace-not-found = There is no workspace "{ $name }".
workspace-name-invalid = "{ $name }" can't be the name of a workspace.
workspace-name-invalid-hint = Use letters, digits, spaces, "-" and "_", at most 64 characters.
workspace-in-use = The workspace "{ $name }" is in use by another Glyphkeel program: an agent server (`glyphkeel mcp`) or a command that is still running.
workspace-in-use-hint = Stop the agent server, or let the command finish, then try again.
workspace-in-use-app = The workspace "{ $name }" is open in the Glyphkeel app.
workspace-in-use-app-hint = Switch the app to another workspace, or close it, then try again.
workspace-rename-failed = The workspace "{ $name }" could not be renamed: { $error }
workspace-choice-no-folder = There is no folder for the personal settings: no home folder is set.
workspace-choice-not-saved = The workspace you chose could not be remembered: { $error }

## Recurring tasks

recurrence-rule-missing = Say how the task repeats: give `text` (every monday) or `every`.
recurrence-number-range = The number is out of range.
recurrence-weekday-missing = Give the weekday for the week of the month.
recurrence-ahead-from-completion = Occurrences counted from completion can only be made when the last one is closed.
recurrence-days-ahead = Make occurrences at most { $max } days ahead.
recurrence-task-closed = { $task } is closed; make an open task recurring.
recurrence-no-dates = The rule has no dates: it ends before its first one.
recurrence-not-recurring = { $task } doesn't repeat.
recurrence-unreadable = The task's recurrence rule can't be read.
recurrence-no-more = The rule of { $task } has no more dates.
# Lists of names, as in "Monday, Wednesday and Friday": two items; the
# first item and the rest; an item in the middle and the rest; the last two.
recurrence-list-two = { $first } and { $second }
recurrence-list-start = { $first }, { $second }
recurrence-list-middle = { $first }, { $second }
recurrence-list-end = { $first } and { $second }
recurrence-nth-weekday = { $nth ->
        [1] first { $weekday }
        [2] second { $weekday }
        [3] third { $weekday }
        [4] fourth { $weekday }
        [5] fifth { $weekday }
       *[other] last { $weekday }
    }
recurrence-daily = { $interval ->
        [one] Every day
       *[other] Every { $interval } days
    }
recurrence-weekly = { $interval ->
        [one] Every week on { $days }
       *[other] Every { $interval } weeks on { $days }
    }
recurrence-monthly-day = { $interval ->
        [one] Every month on day { $day }
       *[other] Every { $interval } months on day { $day }
    }
recurrence-monthly-last-day = { $interval ->
        [one] Every month on the last day
       *[other] Every { $interval } months on the last day
    }
recurrence-monthly-weekday = { $interval ->
        [one] Every month on the { $weekday }
       *[other] Every { $interval } months on the { $weekday }
    }
recurrence-yearly-day = { $interval ->
        [one] Every year on { $month } { $day }
       *[other] Every { $interval } years on { $month } { $day }
    }
recurrence-yearly-last-day = { $interval ->
        [one] Every year on the last day of { $month }
       *[other] Every { $interval } years on the last day of { $month }
    }
recurrence-yearly-weekday = { $interval ->
        [one] Every year on the { $weekday } of { $month }
       *[other] Every { $interval } years on the { $weekday } of { $month }
    }
recurrence-after-done-days = { $interval ->
        [one] 1 day after it is done
       *[other] { $interval } days after it is done
    }
recurrence-after-done-weeks = { $interval ->
        [one] 1 week after it is done
       *[other] { $interval } weeks after it is done
    }
recurrence-after-done-months = { $interval ->
        [one] 1 month after it is done
       *[other] { $interval } months after it is done
    }
recurrence-after-done-years = { $interval ->
        [one] 1 year after it is done
       *[other] { $interval } years after it is done
    }
recurrence-with-until = { $rule }, until { $until }
recurrence-with-count = { $count ->
        [one] { $rule }, once
       *[other] { $rule }, { $count } times
    }
weekday-monday = Monday
weekday-tuesday = Tuesday
weekday-wednesday = Wednesday
weekday-thursday = Thursday
weekday-friday = Friday
weekday-saturday = Saturday
weekday-sunday = Sunday
month-january = January
month-february = February
month-march = March
month-april = April
month-may = May
month-june = June
month-july = July
month-august = August
month-september = September
month-october = October
month-november = November
month-december = December

## Templates

template-not-found = There is no template "{ $template }".
template-not-found-hint = Name a project template, or a task template of the project given with `project`, or use its ID from template.list.
template-name-ambiguous = Several templates are named "{ $template }".
template-name-ambiguous-hint = Give `project`, or use the template's ID from template.list.
template-built-in = The template "{ $template }" comes with Glyphkeel and can't be changed or deleted.
template-built-in-hint = Make a project from it, change that project, and save it as a template of your own.
template-name-taken = There is already a template named "{ $template }".
template-name-taken-hint = Choose another name, or change that template.
template-one-source = Give exactly one of `from_task`, `from_project`, `task` and `setup`.
template-kind-mismatch = A task template holds a task, and a project template a project's set-up.
template-needs-project = A task template belongs to a project: give `project`.
template-unreadable = The template's content can't be read.
template-project-gone = The project of the template "{ $template }" no longer exists; give `project`.
template-project-needs-name = A project template makes a project: give its `name` and `key`.
template-sprint-active-only = A template can only name the sprint `active` (the sprint running when a task is made from it), not "{ $sprint }".
template-too-many-tasks = A template makes at most { $max } tasks.
template-too-many-pages = A template makes at most { $max } wiki pages.
template-under-later = A subtask can only sit under a subtask listed before it.
template-name-twice = "{ $name }" is listed twice.
template-needs-todo-status = The statuses need at least one to-do status for new tasks.
template-one-default-type = Only one type can be the default.
type-due-offset-range = The default due date of { $type } must be 0 to 3650 days after a task is made.
## Status rules and rules for agents

rule-required = { $field ->
        [description] { $task } needs a description before it can enter { $status }.
        [priority] { $task } needs a priority before it can enter { $status }.
        [start_date] { $task } needs a start date before it can enter { $status }.
        [due_date] { $task } needs a due date before it can enter { $status }.
        [estimate] { $task } needs an estimate before it can enter { $status }.
        [labels] { $task } needs at least one label before it can enter { $status }.
        [parent] { $task } needs a parent task before it can enter { $status }.
        [fix_version] { $task } needs a version before it can enter { $status }.
        [custom] { $task } needs a value in "{ $name }" before it can enter { $status }.
       *[other] { $task } needs a value in { $name } before it can enter { $status }.
    }
rule-required-hint = { $more ->
        [0] Fill it in first; the project's settings list the rules of each status.
        [one] Fill it in first, and one more required field; the project's settings list the rules of each status.
       *[other] Fill it in first, and { $more } more required fields; the project's settings list the rules of each status.
    }
rule-read-only = { $field ->
        [title] The title of { $task } can't change while it is in { $status }.
        [description] The description of { $task } can't change while it is in { $status }.
        [type] The type of { $task } can't change while it is in { $status }.
        [priority] The priority of { $task } can't change while it is in { $status }.
        [start_date] The start date of { $task } can't change while it is in { $status }.
        [due_date] The due date of { $task } can't change while it is in { $status }.
        [estimate] The estimate of { $task } can't change while it is in { $status }.
        [progress] The progress of { $task } can't change while it is in { $status }.
        [labels] The labels of { $task } can't change while it is in { $status }.
        [parent] The parent of { $task } can't change while it is in { $status }.
        [fix_version] The version of { $task } can't change while it is in { $status }.
        [custom] "{ $name }" of { $task } can't change while it is in { $status }.
       *[other] { $name } of { $task } can't change while it is in { $status }.
    }
rule-read-only-hint = Move the task to another status first, or change the rules of the status in the project's settings.
rule-agents-may-not-enter = Agents may not move tasks into { $status } in { $project }, so { $task } can't go there.
rule-agent-field = { $field ->
        [title] Agents may not change the title of tasks in { $project }, so { $task } keeps its title.
        [description] Agents may not change the description of tasks in { $project }, so { $task } keeps its description.
        [type] Agents may not change the type of tasks in { $project }, so { $task } keeps its type.
        [priority] Agents may not change the priority of tasks in { $project }, so { $task } keeps its priority.
        [start_date] Agents may not change the start date of tasks in { $project }, so { $task } keeps its start date.
        [due_date] Agents may not change the due date of tasks in { $project }, so { $task } keeps its due date.
        [estimate] Agents may not change the estimate of tasks in { $project }, so { $task } keeps its estimate.
        [progress] Agents may not change the progress of tasks in { $project }, so { $task } keeps its progress.
        [labels] Agents may not change the labels of tasks in { $project }, so { $task } keeps its labels.
        [parent] Agents may not change the parent of tasks in { $project }, so { $task } keeps its parent.
        [fix_version] Agents may not change the version of tasks in { $project }, so { $task } keeps its version.
        [custom] Agents may not change "{ $name }" of tasks in { $project }, so { $task } keeps its value.
       *[other] Agents may not change { $name } of tasks in { $project }.
    }
rule-agent-hint = The person set this rule for agents. Leave the change to them, for example by saying in a comment what should change.
rule-field-not-allowed = { $rule ->
        [required] "{ $field }" can't be required before entering a status.
        [read_only] "{ $field }" can't be made read-only in a status.
        [set] "{ $field }" can't be set on entering a status.
        [clear] "{ $field }" can't be cleared on entering a status.
        [agents] "{ $field }" can't be kept from agents.
       *[other] "{ $field }" can't be named in this rule.
    }
rule-field-twice = "{ $field }" is listed twice.
rule-too-many-fields = A rule lists at most { $max } fields.
rule-custom-field-unknown = There is no custom field with the ID { $id } in { $project }.
rule-set-value = { $field ->
        [start_date] A start date set on entering a status can only be "today", not "{ $value }".
        [due_date] A due date set on entering a status can only be "today", not "{ $value }".
        [progress] Progress is a whole number from 0 to 100; "{ $value }" is not.
        [priority] "{ $value }" is not a priority; expected none, low, normal, high or urgent.
       *[other] "{ $value }" can't be set here.
    }
rule-set-and-cleared = "{ $field }" can't be both set and cleared on entering a status.
rule-required-and-cleared = { $field ->
        [custom] "{ $name }" can't be both required and cleared on entering a status.
       *[other] "{ $name }" can't be both required and cleared on entering a status.
    }
rule-clear-required-field = "{ $name }" is a required field, so a status can't clear it.

## Automation rules

automation-not-found = There is no automation rule "{ $rule }".
automation-not-found-hint = Name a rule by its ID, or by its name with its project; automation.list lists them.
automation-name-ambiguous = Several projects have an automation rule named "{ $rule }".
automation-name-ambiguous-hint = Give the rule's project with `project`, or use its ID.
automation-name-taken = There is already an automation rule named "{ $rule }" here.
automation-name-taken-hint = Choose another name, or change that rule.
automation-field-unknown = "{ $field }" is no field a rule can use here. Use a field's name, or a custom field as `cf:` and its ID.
automation-field-not-used = This kind of trigger or action doesn't use "{ $field }"; leave it out.
automation-field-needed = This kind of trigger or action needs "{ $field }".
automation-too-many-fields = A rule names at most { $max } fields.
automation-time = "{ $time }" is no time of day; write it as HH:MM, for example 09:30.
automation-text-too-long = The text is longer than { $max } characters.
automation-link-kind = A linked task can't be a subtask or a parent; use the action that creates a subtask instead.
automation-set-value = That value doesn't fit "{ $field }".
automation-schedule-needs-condition = A scheduled rule acts on every task its condition matches, so it needs a condition, for example `is:open`.
automation-action-count = A rule has 1 to { $max } actions.
automation-depth-limit = The rule didn't run: { $max } rules had already set each other off after one change.
automation-rate-limit = The rule didn't run: it already ran { $max } times in the last hour. It runs again after that.
automation-draft-name = Test rule
automation-off-status-removed = The rule was turned off: the status "{ $name }" it uses was deleted. Choose another status, then turn the rule on again.
automation-off-label-removed = The rule was turned off: the label "{ $name }" it uses was deleted. Choose another label, then turn the rule on again.
automation-off-type-removed = The rule was turned off: the task type "{ $name }" it uses was deleted. Choose another type, then turn the rule on again.
automation-off-field-removed = The rule was turned off: the custom field "{ $field }" it uses was deleted. Change the rule, then turn it on again.
automation-off-option-removed = The rule was turned off: the custom field "{ $field }" no longer has the option "{ $option }" it sets. Change the rule, then turn it on again.
automation-test-rule-or-draft = Name a saved rule with `rule`, or give one that isn't saved with `draft`; not both.

## Dashboards

folder-not-found = There is no folder "{ $folder }".
folder-not-found-hint = Name a folder by its name or its ID from folder.list.
folder-name-taken = There is already a folder named "{ $folder }".
folder-name-taken-hint = Choose another name, or use that folder.
folder-not-itself = A folder can't be placed next to itself.
folder-with-parent = A sub-project follows its parent, so it can't go into a folder: give either `parent` or `folder`.
folder-subproject = { $project } is a sub-project; only top-level projects go into folders, and sub-projects follow their parent.
folder-not-a-neighbour = { $neighbour } is not another project of the folder { $project } goes to, so { $project } can't be placed next to it.
dashboard-not-found = There is no dashboard "{ $dashboard }".
dashboard-not-found-hint = Name a dashboard of the project given with `project` (or of the whole workspace without one), or use its ID from dashboard.list.
dashboard-name-taken = There is already a dashboard named "{ $dashboard }" here.
dashboard-name-taken-hint = Choose another name, or change that dashboard.
dashboard-widget-not-found = { $count ->
        [0] The dashboard "{ $dashboard }" has no widgets, so it has no widget "{ $widget }".
        [one] The dashboard "{ $dashboard }" has one widget; "{ $widget }" isn't it.
       *[other] The dashboard "{ $dashboard }" has { $count } widgets; none of them is "{ $widget }".
    }
dashboard-widget-not-found-hint = Name a widget by its ID, or by its place in the grid: 1 is the first.
dashboard-setting-unused = A { $kind } widget takes no "{ $setting }" setting.
dashboard-query-too-long = A widget's query is at most { $max } characters long.
dashboard-needs-project = A { $kind } widget needs a project: give one, or pin the dashboard to a project.
dashboard-needs-field = Name the field to count tasks by: status, priority, type, label or a custom field (cf.<name>).
dashboard-field-unknown = Tasks can't be counted by "{ $field }".
dashboard-field-unknown-hint = Use status, priority, type, label, or a custom select or yes/no field as cf.<name>.
dashboard-limit = A widget lists 1 to { $max } rows.
dashboard-days = A widget looks at 1 to { $max } days.
dashboard-text-too-long = A note is at most { $max } characters long.
dashboard-width = A widget is 1, 2 or 3 columns wide.
dashboard-too-many-widgets = A dashboard holds at most { $max } widgets.
dashboard-position = Give a place from 1 to { $max }.
dashboard-project-gone = The widget's project ({ $project }) no longer exists.
dashboard-project-gone-hint = Choose another project for the widget, or remove it.

## Planning reports: velocity, burn-up, estimate accuracy

planning-field-needed = Name the number field to measure by, such as cf.points.
planning-field-unused = A field is named only with the measure "field".
# $field is the custom field's name.
planning-field-not-number = Field "{ $field }" doesn't hold numbers; choose a whole-number or decimal field.
planning-last = Show 1 to { $max } sprints.
workload-weeks = Show 1 to { $max } weeks.
burnup-version-or-sprint = Name a version or a sprint, one of the two.
burnup-sprint-not-started = Sprint "{ $sprint }" hasn't started yet, so it has no burn-up.

## Mirroring a wiki into a folder of Markdown files

# A revision's note, when the text came from the mirrored file.
wiki-mirror-edited-outside = Edited outside Glyphkeel, in the mirrored folder
wiki-mirror-none = Project { $project }'s wiki isn't mirrored to a folder.
wiki-mirror-none-hint = Choose a folder in the wiki's menu, or run `glyphkeel wiki mirror { $project } --to <folder>`.
wiki-mirror-folder-needed = Name the folder to mirror the wiki to.
wiki-mirror-folder-bad = "{ $path }" can't be used as a folder for the wiki.
wiki-mirror-folder-unwritable = The folder "{ $path }" can't be made: { $error }
wiki-mirror-folder-workspace = The wiki can't be mirrored into the workspace's own folder or a folder that holds it: { $path }
wiki-mirror-folder-gone = The mirrored folder "{ $path }" isn't there.
wiki-mirror-folder-gone-hint = Connect the drive it is on, or choose the folder again. Nothing in the wiki was changed.
wiki-mirror-encrypted = This workspace is encrypted, and the mirrored files are not: anyone who can open the folder can read the pages.
wiki-mirror-encrypted-hint = Confirm that the pages may be written as plain files (`--plain-files`).
wiki-mirror-unreadable = The mirrored folder "{ $path }" can't be read: { $error }
wiki-mirror-setting-unsaved = The folder for the wiki couldn't be kept in your personal settings: { $error }
wiki-mirror-write-failed = { $path } can't be written in the mirrored folder: { $error }
