<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Backup and restore

A backup is a checked copy of a workspace: its database and its stored files.
Glyphkeel makes them on a schedule by itself, every day unless you choose
otherwise, and you can make one at any time.

## What Glyphkeel does by itself

- **Every day** the workspace is used, the first Glyphkeel program to open it
  (the app, a command or an agent) makes a **Daily** backup, or as the
  [schedule](#automatic-backups) says.
- **Before an upgrade** of the database to a new version, it makes a backup of
  that kind.
- **Before a restore**, it backs up the current state, so a restore can be taken
  back.
- Before a large change by an agent, it makes a **Safety copy**.

Each backup is written under a temporary name, checked with SQLite's integrity
check, and only then kept. Stored files are copied once and shared by all
backups, so a new backup takes little room.

### What is kept

| Kind | Kept |
|---|---|
| Daily | The last 7, or as the schedule says |
| Weekly | The last 4, or as the schedule says. A daily backup that ages out becomes its week's weekly one |
| Monthly | None, or as the schedule says. A weekly backup that ages out becomes its month's monthly one |
| Before an upgrade, Before a restore, Safety copy | The last 3 of each |
| Made by hand | All, until you delete them |

Stored files that no backup needs any more are removed when old backups go.
Glyphkeel only ever removes backups its list names and stored files it copied:
other files in the backup folder are left alone.

## Automatic backups

Preferences › Data and backups › **Automatic backups** sets when backups are
made by themselves:

- **Schedule:** **Off**, **Daily** or **Weekly**, on a **Day** of the week.
- **At a set time:** the local time of day. Without it, a backup is made once a
  day (or a week) has passed since the last one.
- **Daily backups kept**, **Weekly backups kept** and **Monthly backups kept**:
  how many of each stay. The first daily backup of a week to age out is kept as
  the week's weekly one, and the first weekly one of a month as its monthly
  one.

Automatic backups go to the [backup folder](#where-backups-are-kept): choose one
on a second disk, or in a folder that Syncthing, Nextcloud or Dropbox copies
elsewhere. Only you set the schedule and the folder, in the app; agents can't.

- The app makes the backup at the time while it is open. If it was closed at
  that time, the backup is made at the next start, marked as missed.
- Each backup is written under a temporary name, checked (SQLite's integrity
  check, then opened and its tasks counted) and only then kept.
- If the folder is missing (a drive that isn't connected), full or can't be
  written, a notification says so, the backups made before stay as they were,
  and Glyphkeel tries again an hour later.
- Each automatic backup is listed in the [activity](guide/history-and-trash.md)
  with its result. **Last automatic backup** and **Next automatic backup** show
  the same in Preferences; **Run now** makes one at once.

An encrypted workspace's backups are encrypted too, and restoring one asks for
the passphrase.

### With a systemd timer or cron

`glyphkeel backup run --scheduled` makes the automatic backup when the schedule
says one is due, and does nothing otherwise; it leaves the work to the app when
the app has the workspace open. A systemd user timer that runs it every hour:

```ini
# ~/.config/systemd/user/glyphkeel-backup.service
[Unit]
Description=Glyphkeel automatic backup

[Service]
Type=oneshot
ExecStart=glyphkeel backup run --scheduled --quiet
```

```ini
# ~/.config/systemd/user/glyphkeel-backup.timer
[Unit]
Description=Glyphkeel automatic backup, every hour

[Timer]
OnCalendar=hourly
Persistent=true

[Install]
WantedBy=timers.target
```

```sh
systemctl --user daemon-reload
systemctl --user enable --now glyphkeel-backup.timer
```

With cron, the same line every hour:

```text
0 * * * * glyphkeel backup run --scheduled --quiet
```

`glyphkeel backup run` without `--scheduled` makes one now. For an encrypted
workspace, a timer has no terminal to ask for the passphrase on: the command
then needs `GLYPHKEEL_PASSPHRASE`
([Encryption and the app lock](guide/encryption-and-lock.md)), which puts the
passphrase in the timer's configuration, so think twice about it; the app's own
schedule needs none.

## Where backups are kept

| Platform | Folder |
|---|---|
| Linux | `~/.local/share/glyphkeel/backups/<workspace>/` |
| Linux, Flatpak | `~/.var/app/io.github.sorrelfox.Glyphkeel/data/glyphkeel/backups/<workspace>/` |
| Windows | `%LOCALAPPDATA%\Glyphkeel\backups\<workspace>\` |

To keep backups elsewhere, for example on another disk, choose Preferences ›
Data and backups › **Backup folder** › **Change…**. New backups go there; the
ones made before stay where they are. **Use default** goes back.

Backups on the same disk protect against mistakes, not against a broken disk.
Copy the backup folder to another disk or computer from time to time, or set the
backup folder to one.

## Making a backup

- In the app: **Back up now** in the **Main menu**, in the command palette, or in
  Preferences › Data and backups.
- On the command line: `glyphkeel backup create`.

## Checking a backup

In Preferences › Data and backups, **Check** next to a backup reads the
database copy and every stored file it needs, and reports any problem. On the
command line:

```sh
glyphkeel backup list
glyphkeel backup verify 2026-11-26T091200Z
```

## Restoring

A restore replaces the **whole workspace** with the backup. To get back only one
deleted task or page, look in the [trash](guide/history-and-trash.md#the-trash)
first; to undo a change, use [the history](guide/history-and-trash.md).

1. Quit the MCP clients and close the terminals that use the workspace. Other
   programs that have it open must restart after the restore.
2. In Preferences › Data and backups, choose **Restore…** next to the backup,
   and confirm.
3. Glyphkeel first backs up the current state, as **Before a restore**, then
   restores and reopens the workspace.

On the command line:

```sh
glyphkeel backup restore 2026-11-26T091200Z
```

It asks before it replaces anything; `--yes` confirms in advance, for scripts.

If the restore was a mistake, restore the **Before a restore** backup it made.

## Deleting a backup

**Delete…** next to a backup, or `glyphkeel backup delete <name>`, deletes it
for good, with the stored files that only it used.

## Moving to another computer

There are two ways:

- **An export** moves projects. Export the whole workspace to an archive and
  import it on the other computer, where its projects are added to the
  workspace there ([Export and import](guide/export-import.md)).
- **A backup** moves the workspace exactly as it was. On the new computer,
  install Glyphkeel and start it once, so that it makes the workspace. Quit it,
  copy the old computer's backup folder of the workspace over the new one (this
  replaces the new computer's list of backups), and restore the backup you want.

Don't copy a workspace folder while a Glyphkeel program has it open, and don't
keep a workspace in a cloud-synced folder; see
[Data and settings](data-and-settings.md).

## Before uninstalling

Removing Glyphkeel never deletes your workspaces or backups. If you mean to
delete the data folder too, make an export first if you might want your tasks
again.
