# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Importing the exports of other tools: Trello, Todoist, GitHub issues and
# Markdown notes; and the imported history in the activity log.

action-import-tool = Import from another tool…
project-import-tool = Import from another tool…
data-import-tool-about = Bring in a Trello board, a Todoist backup, GitHub issues or Markdown checklists from a file you exported. Nothing is read from those services.

tools-title = Import from another tool
tools-title-into = Import from another tool into { $project }
tools-kind = Exported from
tools-kind-trello = Trello board (JSON)
tools-kind-todoist = Todoist backup (ZIP or CSV)
tools-kind-github = GitHub issues (JSON)
tools-kind-markdown = Markdown notes
tools-about-trello = In Trello, open the board's menu, then Print, export and share, then Export as JSON, and choose the file here. Lists become statuses, cards tasks; attachments become links.
tools-about-todoist = In Todoist, open Settings, then Backups, and download a backup; or export one project as a CSV file. Each project of a backup becomes a project here.
tools-about-github = Run gh issue list --state all --limit 10000 --json number,title,body,state,labels,milestone,createdAt,closedAt,comments,assignees,url > issues.json in the repository, and choose the file here. Importing it again later updates the tasks.
tools-about-markdown = Checklist items become tasks; in a note without checkboxes, every list item does. Nesting gives subtasks, #tags labels, and due dates and priorities as Obsidian's Tasks plugin writes them are read.
tools-new-project = New project
tools-new-key = Key of the new project
tools-new-key-auto = Key (made from the name)
tools-choose-file = Choose the file…
tools-file-name = File in the exports folder
tools-choose-folder = Choose a folder…
tools-paste = Or paste the note
tools-paste-placeholder = - [ ] Book the hall #event
tools-pasted = The pasted note
tools-other-file = Start over
tools-keep-dates = Keep the dates and history of the other tool
tools-archived = Import archived cards, as closed tasks
tools-card-people = Keep the people of each card in a field "Trello people"
tools-sections-as = Sections become
tools-headings-as = Headings become
tools-as-statuses = Statuses
tools-as-labels = Labels
tools-as-nothing = Nothing
tools-pull-requests = Also import pull requests
tools-priorities = Priorities written as
tools-priorities-none = Only Obsidian's marks
tools-priorities-bangs = !!! urgent, !! high, ! normal
tools-priorities-letters = (A) to (D), as in todo.txt
tools-write-back = Write the new keys into the file, keeping a copy of it
tools-summary = What the import makes
tools-summary-items = { $count ->
        [one] One item in the file
       *[other] { $count } items in the file
    }
tools-summary-created = { $count ->
        [0] No new tasks
        [one] One new task
       *[other] { $count } new tasks
    }
tools-summary-updated = { $count ->
        [one] One task updated
       *[other] { $count } tasks updated
    }
tools-summary-unchanged = { $count ->
        [one] One task already up to date
       *[other] { $count } tasks already up to date
    }
tools-summary-skipped = { $count ->
        [0] Nothing left out
        [one] One item left out
       *[other] { $count } items left out
    }
tools-summary-subtasks = { $count ->
        [0] No subtasks
        [one] One subtask
       *[other] { $count } subtasks
    }
tools-summary-comments = { $count ->
        [0] No comments
        [one] One comment
       *[other] { $count } comments
    }
tools-summary-dated = { $count ->
        [one] One task keeps its dates
       *[other] { $count } tasks keep their dates
    }
tools-summary-recurring = { $count ->
        [one] One repeating task
       *[other] { $count } repeating tasks
    }
tools-summary-new-project = New project { $key }
tools-statuses = Statuses
tools-source-status-trello = List
tools-source-status-todoist = Section
tools-source-status-github = State
tools-source-status-markdown = Heading
tools-status-here = Status here
tools-status-here-of = Status for { $name }
tools-status-new = New
tools-status-category = Category
tools-status-category-of = Category of { $name }
tools-status-items = Items
tools-category-todo = To do
tools-category-in_progress = In progress
tools-category-done = Done
tools-category-cancelled = Cancelled
tools-file-problems = Problems of the file
tools-tree = The items
tools-tree-empty = The file has no items.
tools-tree-more = { $count ->
        [one] One more item
       *[other] { $count } more items
    }
tools-item-level = Subtask, level { $level }:
tools-item-due = Due { $date }
tools-item-checklist = Checklist { $done } of { $total }
tools-outcome-updated = Updated
tools-outcome-unchanged = Up to date
tools-outcome-skipped = Left out
tools-import-start = { $count ->
        [0] Import
        [one] Import one task
       *[other] Import { $count } tasks
    }
tools-imported = { $count ->
        [one] Imported one task into { $projects }.
       *[other] Imported { $count } tasks into { $projects }.
    }

activity-show-imported = Show imported history
activity-imported-from = Imported from { $source ->
        [archive] an archive
        [csv] a CSV file
        [trello] Trello
        [todoist] Todoist
        [github] GitHub
        [markdown] Markdown
       *[other] { $source }
    }
