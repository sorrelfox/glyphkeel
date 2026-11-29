<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Importing from other tools

Glyphkeel brings in your work from other tools through the files those tools
let you export: a Trello board, a Todoist backup, a repository's GitHub issues,
and Markdown notes with checklists. It never connects to those services: you
export the file yourself, and Glyphkeel reads only that file.

CSV files, such as exports of Jira and Redmine, have their own import: see
[Export and import](export-import.md#tasks-from-a-csv-file).

## How an import works

Choose **Import from another tool…** in the **Main menu**, in a project's menu,
or on **Preferences → Data and backups**.

1. **Exported from:** Trello, Todoist, GitHub issues or Markdown notes.
2. **Project:** an existing project, or **New project**. A new project is named
   after the board, repository or file; its key is made from the name unless
   you type one.
3. **Choose the file.** Glyphkeel checks it and shows what the import would
   make, without changing anything yet:
   - **Statuses:** what each Trello list, Todoist section, GitHub state or
     Markdown heading becomes. Type another status to send it there; a status
     that doesn't exist yet is marked **New**, and you choose its category.
   - **What the import makes:** the counts of tasks, subtasks, comments, items
     left out, and tasks that keep their dates.
   - **The items:** every card, task, issue or checklist item as a tree, with
     its key, status, labels and due date, and what couldn't be read.
4. **Import.** The import is one change: a single **Undo** in its notice (or in
   [History](history-and-trash.md)) moves everything it made to the trash.

Every import runs as you, and History records it as your change.

## Original dates and history

With **Keep the dates and history of the other tool** (on by default), imported
tasks keep the times the other tool knows:

- when each task was **created**, and when it was **closed**;
- when it moved between statuses, where the file has that (Trello's list moves,
  the CSV columns `Status Category Changed` of Jira);
- the sprint a task was in, for CSV files with a `Sprint` column that names a
  sprint of the project.

The past is written into the task's history at those times, marked
**Imported from Trello** (or the tool it came from). A task with only a
creation and a close time is taken to have started in the project's first
to-do status. So the reports work right after the move: created against
closed, cumulative flow, cycle and lead time, sprint burndowns, and history
queries such as `changed:status>-30d` or `was:status:Review`.

Times in the future and times before 1990 are left out. Ordinary changes can't
set these times: only an import writes them, and only for the tasks it makes.

**Undo** of an import moves its tasks to the trash; the record of their past
stays in History. The activity log has **Show imported history** to hide those
rows.

Archives exported from Glyphkeel keep all history with its times
([Export and import](export-import.md)).

## Trello

In Trello, open the board's menu, then **Print, export and share → Export as
JSON**, and choose the saved file.

| Trello | Glyphkeel |
|---|---|
| Board | the project, or a new one with the board's name |
| Lists, in order | statuses; a list named Done (or Complete) and the board's last list are done |
| Cards | tasks: name, description, start and due date; a due date marked complete closes the task |
| Labels | labels, with the nearest colour |
| Checklists | Markdown checklists in the description, one heading per checklist; the card shows its progress |
| Comments | comments, starting with who wrote them and when |
| Attachments | links in the description; files are not fetched |
| Archived cards and lists | left out, or imported as closed tasks with **Import archived cards** |
| Members | left out, or kept in a field "Trello people" |
| Creation time | from the card's ID; list moves from the board's actions |

## Todoist

In Todoist, open **Settings → Backups** and download a backup (a `.zip` file),
or export one project as a CSV file. Glyphkeel reads these CSV files; it doesn't
read the JSON of Todoist's API, which counts priorities the other way round.

| Todoist | Glyphkeel |
|---|---|
| Project (one CSV file each) | a project; imported into a project, each becomes a sub-project of it |
| Sections | statuses in order, with a Done status added; or labels |
| Tasks | tasks: content, description, priority, due date |
| Indent | subtasks of the task above with a smaller indent |
| `@labels` in the content | labels |
| Priority 1, 2, 3, 4 | urgent, high, normal, none (Todoist's 1 is the highest) |
| Repeating dates (`every monday`) | repeating tasks, where the rule is one Glyphkeel reads |
| Notes | comments |

Dates and repeats that can't be read are listed when the file is checked, and
the original text is kept in the task's description.

## GitHub issues

In the repository, run the GitHub command line:

```sh
gh issue list --state all --limit 10000 \
  --json number,title,body,state,labels,milestone,createdAt,closedAt,comments,assignees,url \
  > issues.json
```

and choose `issues.json`.

| GitHub | Glyphkeel |
|---|---|
| Issue | a task: title and body; open issues go to the first to-do status, closed ones to the first done status |
| Number and address | a field **GitHub #** (search it with `cf.github>100`) and a link at the top of the description |
| Labels | labels, with the nearest colour |
| Milestone | a version with its due date; the task is planned for it |
| Created and closed | the task's dates |
| Comments | comments, starting with who wrote them and when |
| Pull requests | left out, unless **Also import pull requests** |

Import the same file again later, and the tasks it made are brought up to date
instead of made again: the counts say how many were updated and how many were
already up to date.

## Markdown notes

Choose a `.md` file, a folder of them (with the folders inside it), or paste a
note into the dialog.

- `- [ ] text` is an open task, `- [x] text` a closed one. In a note without any
  checkboxes, every list item is a task.
- An item inside another is its subtask.
- Headings become labels of the items under them, statuses, or nothing.
- `#tags` become labels.
- `due 2026-12-01` (or `due: tomorrow`) is the due date.
- The marks of Obsidian's Tasks plugin are read: 📅 due, 🛫 start, ⏳ scheduled,
  ✅ done, ➕ created, 🔁 repeats, and the priorities 🔺 ⏫ 🔼 🔽 ⏬.
- Optionally, `!!!`, `!!` and `!` or `(A)` to `(D)` are priorities.
- Lines under an item that aren't items of their own become its description.
  Code blocks are left alone.

**Write the new keys into the file** (off by default, files only) puts each new
task's key at the start of its item, and keeps a copy of the file as it was
next to it (`notes.md.bak`). Importing the file again leaves those items out.

## From the command line and agents

```sh
glyphkeel import trello board.json --project TM --dry-run
glyphkeel import trello board.json --new-key GARDEN
glyphkeel import todoist todoist-backup.zip --project HOME
glyphkeel import github issues.json --project TM --keep-dates false
glyphkeel import markdown notes/ --project TM --headings-as labels
glyphkeel import markdown --text "- [ ] Book the hall" --project TM
```

Agents use the tools `import_trello`, `import_todoist`, `import_github_issues`
and `import_markdown` of the admin toolset, with files in the workspace's
`exports` folder ([Working with AI agents](../mcp.md)).
