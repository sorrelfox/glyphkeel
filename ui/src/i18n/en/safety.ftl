# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# History and data safety: the activity feed, the trash, backups, export
# and import, and moving things to the trash.

## Screens and actions

view-trash = Trash
view-activity = Activity
action-trash = Trash
action-activity = Activity
preferences-page-data = Data and backups

## Moving to the trash

trash-move = { $count ->
    [one] Move to trash
   *[other] Move { $count } tasks to trash
}
trash-tasks-moved = { $count ->
    [one] { $total ->
        [one] Moved one task to the trash
       *[other] Moved a task and its subtasks to the trash ({ $total } in all)
    }
   *[other] Moved { $count } tasks to the trash
}
history-task-trashed = Moved to the trash
history-task-restored = Restored from the trash

## The trash

trash-toolbar = Trash actions
trash-filter-kind = Kind of item
trash-filter-project = Project
trash-kind-all = Everything
trash-kind-task = Task
trash-kind-project = Project
trash-kind-wiki_page = Wiki page
trash-kind-comment = Comment
trash-kind-file = File
trash-kind-file_version = Earlier version of a file
trash-file-version = Version { $number }
trash-kind-time_entry = Time entry
trash-restore = Restore
trash-purge = Delete for good
trash-empty = Empty trash
trash-about = { $days ->
    [one] Items stay in the trash for one day; then they are deleted for good.
   *[other] Items stay in the trash for { $days } days; then they are deleted for good.
}
trash-none = The trash is empty.
trash-more = Show more
trash-select-all = Select everything shown
trash-select = Select { $title }
trash-untitled = (untitled)
trash-on-task = on { $key }
trash-contains = { $count ->
    [one] with one more item
   *[other] with { $count } more items
}
trash-column-item = Item
trash-column-kind = Kind
trash-column-project = Project
trash-column-deleted = Deleted
trash-column-purged = Deleted for good
trash-deleted-by = { $actor } · { $time }
trash-days-left = { $days ->
    [0] today
    [one] in one day
   *[other] in { $days } days
}
trash-restored = { $total ->
    [one] Restored one item
   *[other] Restored { $total } items
}
trash-purged = { $total ->
    [one] Deleted one item for good
   *[other] Deleted { $total } items for good
}

## The activity feed

activity-filters = Filters
activity-filter-project = Project
activity-filter-actor = Who
activity-actor-all = Everyone
activity-actor-user = People
activity-actor-agent = Agents
activity-from = From
activity-to = To
activity-clear-filters = Clear filters
activity-count = { $shown } of { $total }
activity-none = No changes recorded yet.
activity-none-matching = No changes match the filters.
activity-loading = Loading older changes…
activity-column-when = When
activity-column-who = Who
activity-column-what = What
activity-column-project = Project
activity-column-revert = Revert
# A task the change belongs to, as it is now: "TM-41: Fix the login".
activity-task = { $key }: { $title }
activity-created = { $entity } created
activity-changed = { $entity } changed
activity-trashed = { $entity } moved to the trash
activity-restored = { $entity } restored
activity-purged = { $entity } deleted for good
activity-entity-task = Task
activity-entity-project = Project
activity-entity-comment = Comment
activity-entity-attachment = File
activity-entity-time_entry = Time entry
activity-entity-work_kind = Kind of work
activity-entity-relation = Link
activity-entity-status = Status
activity-entity-task_type = Task type
activity-entity-label = Label
activity-entity-layout = Board layout
activity-entity-list_layout = List layout
activity-entity-gantt_layout = Gantt chart layout
activity-entity-view = Saved view
activity-entity-wiki_page = Wiki page
activity-entity-settings = Settings
activity-entity-timer = Timer
activity-entity-description = Description
activity-entity-series = Recurring series
activity-entity-template = Template
activity-entity-other = Item

## Search inside files

file-index-title = Search inside files
file-index-about = Search reads the text inside attached text, PDF and Office files, in the background and without other programs. Scanned PDFs are found by their names only.
file-index-progress = Files read
file-index-read = { $read } of { $files }
file-index-waiting = { $count ->
    [one] { $count } file waiting to be read
   *[other] { $count } files waiting to be read
  }
file-index-done = All files read
file-index-with-text = With text
file-index-skipped = No text found
file-index-skipped-about = Scanned, encrypted, damaged or too large to read safely; found by their names only.
file-index-again = Read again
file-index-again-about = Reads every attached file again in the background. Search keeps finding what it found until each file is read.
file-index-again-started = Reading the attached files again.

## Backups

backups-title = Backups
backups-about = A backup is a checked copy of the database and the stored files. The app makes them on the schedule below and keeps the recent ones.
backups-folder = Backup folder
backups-folder-about = Where backups are made from now on. Backups made before stay where they are.
backups-folder-change = Change…
backups-folder-default = Use default
backups-folder-changed = Backups go to the new folder from now on.
backups-folder-old-stay = Backups made before stay in the old folder.
backups-last = Last backup
backups-never = None yet
backups-now-about = Make a backup of the workspace now.
backups-making = Backing up…
backups-list = Backups kept
backups-column-made = Made
backups-column-kind = Kind
backups-column-size = Size
backups-column-check = Check
backups-column-actions = Actions
backups-files = { $count ->
    [one] one stored file
   *[other] { $count } stored files
}
backups-unchecked = Not checked
backups-checking = Checking…
backups-check-ok = { $count ->
    [one] Good; one file checked
   *[other] Good; { $count } files checked
}
backups-check-problems = { $count ->
    [one] One problem
   *[other] { $count } problems
}
backups-verify = Check
backups-restore = Restore…
backups-delete = Delete…
backup-kind-daily = Daily
backup-kind-weekly = Weekly
backup-kind-monthly = Monthly
backup-kind-manual = Made by hand
backup-kind-pre_migration = Before an upgrade
backup-kind-safety = Safety copy
backup-kind-pre_restore = Before a restore
backup-made = Backup made: { $name }

## Automatic backups

backups-auto-title = Automatic backups
backups-auto-about = Automatic backups go to the backup folder while the app is open. If the app was closed at the scheduled time, the backup is made at the next start. A timer can run them too: glyphkeel backup run --scheduled.
backups-auto-frequency = Schedule
backups-auto-frequency-off = Off
backups-auto-frequency-daily = Daily
backups-auto-frequency-weekly = Weekly
backups-auto-weekday = Day
backups-auto-at-time = At a set time
backups-auto-at-time-about = Local time of day.
backups-auto-any-time-about = Off: once a day (or a week) has passed since the last one.
backups-auto-time = Time of day
backups-auto-keep-daily = Daily backups kept
backups-auto-keep-weekly = Weekly backups kept
backups-auto-keep-weekly-about = The first daily backup of each week to age out is kept as its weekly one.
backups-auto-keep-monthly = Monthly backups kept
backups-auto-keep-monthly-about = The first weekly backup of each month to age out is kept as its monthly one.
backups-auto-unit = { $count ->
        [one] backup
       *[other] backups
    }
backups-auto-last = Last automatic backup
backups-auto-last-ok = { $at }, { $size }
backups-auto-last-missed = { $at }, { $size } (missed, made at the next start)
backups-auto-last-failed = Failed { $at }: { $error }
backups-auto-next = Next automatic backup
backups-auto-next-off = None: the schedule is off
backups-auto-run = Run now
backups-auto-run-about = Make the automatic backup now, into the backup folder, kept by the rules above.
backup-deleted = Backup deleted: { $name }
backup-restored = Workspace restored from { $name }
backup-restored-previous = The state before is kept as the backup { $name }.

## Export and import

transfer-title = Export and import
transfer-export-about = Write projects, or the whole workspace, to an archive of JSON and Markdown files with the attachments.
transfer-import-about = Add the projects of an archive to this workspace. Nothing that is here already changes.
transfer-export-title = Export
transfer-export-scope = What to export
transfer-scope-all = The whole workspace
transfer-scope-some = Chosen projects
transfer-export-projects = Projects to export
transfer-export-subprojects = Each project is exported with its sub-projects.
transfer-format-label = Format
transfer-format-zip = One .zip file
transfer-format-folder = A folder
transfer-export-choose = Choose where…
transfer-export-start = Export
transfer-export-browser = The archive goes to the workspace's exports folder.
transfer-encrypt = Encrypt this export
transfer-encrypt-about = An encrypted export is one .zip file. It opens only in Glyphkeel, with this workspace's passphrase.
transfer-exported-encrypted = The export is encrypted with this workspace's passphrase.
transfer-import-encrypted = { $name } is an encrypted export. Enter the passphrase of the workspace it came from.
# Saving an export the window makes (a list or report as CSV or JSON, a chart as a picture) in an encrypted workspace.
export-file-title = Save the export
export-file-encrypt-about = An encrypted file opens only in Glyphkeel, with this workspace's passphrase: in the import dialog, or with "glyphkeel decrypt-export".
export-file-plain-about = The file is saved unencrypted. Anyone who can read it sees its content.
export-file-download = Download
export-file-encrypt-browser = Only the desktop app can encrypt an export. Turn "Encrypt this export" off to download it unencrypted.
transfer-import-passphrase = Passphrase
transfer-import-passphrase-wrong = That passphrase does not open the export.
transfer-import-open = Open
# The archive's file name: a .zip file, or a folder without an extension.
transfer-export-name = { $format ->
    [zip] glyphkeel-export-{ $date }.zip
   *[folder] glyphkeel-export-{ $date }
}
transfer-exporting = Exporting…
transfer-exported = { $count ->
    [one] Exported one project
   *[other] Exported { $count } projects
}
transfer-done = Done
transfer-count-projects = Projects
transfer-count-tasks = Tasks
transfer-count-comments = Comments
transfer-count-attachments = Files
transfer-count-wiki_pages = Wiki pages
transfer-count-time_entries = Time entries
transfer-import-title = Import
transfer-import-choose-about = Choose an archive: a .zip file or a folder that this program exported. It is checked completely before anything is imported.
transfer-import-zip = Choose a .zip file…
transfer-import-folder = Choose a folder…
transfer-import-name = Archive in the exports folder
transfer-import-check = Check
transfer-checking = Checking the archive…
transfer-importing = Importing…
transfer-check-ok = { $name } can be imported. It was written by version { $version }.
transfer-taken-title = Taken project keys
transfer-taken-about = { $count ->
    [one] One project key is taken here. Give the project a new key:
   *[other] { $count } project keys are taken here. Give each project a new key:
}
transfer-new-key = New key for { $key }
transfer-import-start = { $count ->
    [one] Import one project
   *[other] Import { $count } projects
}
transfer-imported = { $count ->
    [one] Imported one project
   *[other] Imported { $count } projects
}
transfer-imported-projects = Imported projects

## Deleting a project

project-delete = Delete
project-delete-start = Move to trash…
project-delete-confirm = { $subprojects ->
    [0] Move { $name } and its { $tasks ->
        [one] task
       *[other] { $tasks } tasks
    } to the trash?
   *[other] Move { $name }, its { $subprojects ->
        [one] sub-project
       *[other] { $subprojects } sub-projects
    } and everything in them to the trash?
} It can be restored from there.
project-delete-confirm-button = Move to trash
project-deleted = { $subprojects ->
    [0] { $name } moved to the trash, with { $tasks ->
        [one] one task
       *[other] { $tasks } tasks
    }
   *[other] { $name } and { $subprojects } sub-projects moved to the trash, with { $tasks ->
        [one] one task
       *[other] { $tasks } tasks
    }
}
project-delete-title = Delete { $name }
project-export = Export…
