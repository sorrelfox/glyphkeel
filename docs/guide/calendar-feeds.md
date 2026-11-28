<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Calendar feeds

A calendar feed shows Glyphkeel's dates in your calendar program: GNOME
Calendar, Thunderbird, Evolution or any other that reads iCalendar (`.ics`)
files. There is no server and nothing goes online: Glyphkeel writes a file on
your computer, and the calendar program reads it.

## Making a feed

1. Open Preferences › **Calendar feeds** and choose **New calendar feed**.
2. Give it a **Name**; calendar programs show it as the calendar's name.
3. Write a **Query** in the [query language](../query-language.md), for example
   `is:open has:due`, `project:TM` or `sprint:active`. Only tasks with a date
   take part.
4. Choose the **Options**:
   - **Start to due date as one event:** a task with both dates is one event
     over the whole span; otherwise each task is an event on its due date.
   - **All open milestones:** milestones with a date, whether the query finds
     them or not.
   - **Version dates** and **Sprints:** versions on their due dates, and
     sprints from their start to their end.
   - **Alarms from my reminders:** an alarm at the time of each task's
     reminder.
   - **Hide titles:** each event only says "Task TM-12 due", without the title,
     labels or link.
5. **Keep closed tasks** keeps closed tasks the query finds for that many days;
   0 leaves them out.
6. **Save** writes the file to the workspace's `exports` folder. In the app,
   **Save in folder…** lets you choose another folder.

The list shows each feed's file and when it was last written. **Copy file
path** copies the path to give to the calendar program, and **Open folder**
shows the file in the file manager.

## What is in the file

- Each task is an all-day event on its due date (or over its span). Its title
  is the task's key and title, and its notes have the status, priority, labels
  and a `glyphkeel://open/TM-12` link that opens the task in the app.
- Each event keeps the same identifier, so calendar programs update it when the
  task changes instead of adding it again.
- Alarms are set at the reminder's moment, whatever time zone the calendar
  program uses.

## When the file changes

While the app runs, it writes a feed's file again a few seconds after anything
changes, and once a day, so closed tasks drop off on time. The file is only
written when its text changes. A feed that is switched off with **Keep the file
up to date** stays as it was. Deleting a feed deletes its file.

For a feed in a script, `glyphkeel calendar export` prints the same text once:

```sh
glyphkeel calendar export --query "is:open has:due" > ~/Calendars/tasks.ics
```

## Encrypted workspaces

A feed file is plain text, even when the workspace is
[encrypted](encryption-and-lock.md). For an encrypted workspace, a feed shows
task titles only if you tick **Allow titles in a file that is not encrypted**;
otherwise use **Hide titles**. A feed with titles that was made before the
workspace was encrypted is held back, and its old file is removed, until you
allow titles or hide them.

## Adding a feed to a calendar program

Copy the file path first. Calendar programs take it as a `file://` address:
`file:///home/me/.local/share/glyphkeel/workspaces/Personal/exports/tasks.ics`.

- **GNOME Calendar:** open the menu, **Calendar Settings** (or **Manage
  Calendars**), **Add Calendar**, and under **Import a calendar** or **From the
  web** give the `file://` address. GNOME Calendar reads the file through
  Evolution's calendar service, which notices when it changes.
- **Thunderbird:** **New Calendar**, **On the Network**, give the `file://`
  address as the location, choose **iCalendar (ICS)**, and set **Refresh
  calendar** to every few minutes in its properties.
- **Evolution:** **New**, **Calendar**, type **On the Web**, give the `file://`
  address, and set how often it refreshes.

Events from a feed are read-only in the calendar program: change the task in
Glyphkeel.
