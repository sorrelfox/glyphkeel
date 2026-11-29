<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Working with git

Glyphkeel connects tasks with the git repositories on your computer:

- the commits whose messages name a task's key show with the task;
- `glyphkeel git install-hooks` puts the key from the branch name into your
  commit messages;
- `glyphkeel start TM-41` makes the task's branch, moves the task into progress
  and starts the timer, in one step;
- a repository can name its web home on Forgejo, Gitea, GitLab or GitHub, and
  the task then links to its commits, branches and pull requests there.

All of it works offline. Glyphkeel reads the repositories with the `git`
program you already have, on this computer, without any credentials. Nothing is
ever fetched or pushed, and no forge is contacted: links to a web home are only
built from the address you give, and open in your browser when you click them.
Only commit messages and their details (hash, author, date, branches) are kept,
never code. In an encrypted workspace they are encrypted with the rest.

## Git on this computer

The git features run the `git` program; everything else works without it.

- **deb and rpm:** the packages recommend `git`, so `apt` and `dnf` install it
  with Glyphkeel unless you turn weak dependencies off.
- **Arch Linux:** `git` is an optional dependency: `pacman -S git`.
- **Flatpak:** the sandbox can't see the host's git, so the Flatpak brings its
  own (the one from the Flatpak SDK). Your own git configuration
  (`~/.gitconfig`) is not visible to it; the repository's own `.git/config` is.
  The commit hooks call `glyphkeel`, which git on the host can't find in the
  Flatpak: install the hooks from the deb, rpm or Arch package's command line,
  or leave them out.
- **Windows:** install [Git for Windows](https://gitforwindows.org/), with
  `git` on the `PATH`.

Without git, the command line says "Git could not be started" and exits with
status 4. The app says once that commits can't be read, and doesn't try again
when its window comes to the front until it starts again. **Scan now** in the
project's Git settings tries at once, and the repository shows the error until
a scan succeeds.

## Linking a repository to a project

Open the project's settings and choose **Git**.

- **Add a repository…** opens the system's folder chooser. Choose any folder
  inside the repository's working tree; Glyphkeel keeps its top folder. A
  project may link several repositories, and one repository may be linked to
  several projects.
- **Scan now** reads the commits on every local branch. The app also reads the
  new ones when its window comes to the front, at most every five minutes. A
  first scan reads the whole history; later scans read only what is new.
- **Change folder…** moves a link to another folder; its commits are read again.
- The bin button unlinks a repository. The commits read from it are forgotten;
  the repository itself is not touched. Undo links it again.

Only you choose which folders are read. Agents can see the setting and scan the
linked repositories, but they can't link one.

A repository's folder belongs to this computer: it is kept in your own settings
file (`git_repositories` in `settings.json`), not in the workspace. The
workspace keeps the repository's name, its web home and the commits already
read. On another computer, or in a workspace imported from an archive, the
repository shows **No folder on this computer** and is not read until you
**Choose its folder…** there (`glyphkeel git repo update TM --repository
task-manager --path ~/src/task-manager`).

From the command line:

```sh
glyphkeel git repo add TM --path ~/src/task-manager
glyphkeel git show TM                    # the repositories and the branch template
glyphkeel git scan                       # every project's repositories
glyphkeel git scan --repository .        # only the one you are in
glyphkeel git repo remove TM --repository ~/src/task-manager
```

A scan finds a task by any of its keys, also the old ones, and ignores case:
`tm-41`, `TM-41` and `Fixes: TM-41` all count. Only keys of the workspace's
projects count, so `UTF-8` in a message is not a task. A commit that names a
project made after it was read is found again with `glyphkeel git scan --full`.

## A task's commits

The task panel's **Commits** section (closed until you open it) lists the
commits that name the task, newest first: the short hash with a button that
copies the whole hash, the subject, the author and date, and the local branches
the commit is on. Below them are the task's branches: those whose name holds the
task's key, and the one the branch name template gives.

**Scan now** reads new commits; **Open …** opens a repository's folder in the
file manager.

In the query language, `has:commits` finds the tasks a commit names, and
`commit:3f9a2c1` the tasks one commit names, by its hash or its first
characters.

## Web links: Forgejo, Gitea, GitLab and GitHub

Each linked repository can have a **Web home**: the kind of host and the
repository's address there, such as `https://codeberg.org/owner/repo` (Codeberg
runs Forgejo). When the repository's `origin` remote points at a host, the
setting suggests its address (read from the repository's own configuration,
`git@host:owner/repo.git` and `https://host/owner/repo.git` alike); **Use it**
takes it.

With a web home set, the Commits section adds:

| Link | Forgejo and Gitea | GitLab | GitHub |
|---|---|---|---|
| Commit | `…/commit/<hash>` | `…/-/commit/<hash>` | `…/commit/<hash>` |
| Branch | `…/src/branch/<name>` | `…/-/tree/<name>` | `…/tree/<name>` |
| Compare | `…/compare/<default>...<name>` | `…/-/compare/<default>...<name>` | `…/compare/<default>...<name>` |
| PR #12 | `…/pulls/12` | `…/-/merge_requests/12` | `…/pull/12` |

A pull request is linked when a commit message or a branch name says `#12` or
`!12`. Each link has a button that copies it. The task menu's **Open the branch
in Forgejo** (or the host's name) opens the task's branch.

`glyphkeel git links TM-41` prints the same links, and agents get each commit's
`url` from `list_commits`.

```sh
glyphkeel git repo update TM --repository ~/src/task-manager \
  --web-kind forgejo --web-base https://codeberg.org/owner/task-manager
glyphkeel git links TM-41
```

## Task keys in commit messages

Inside a repository, run:

```sh
glyphkeel git install-hooks
```

It installs a `prepare-commit-msg` hook. When the branch name holds a task key
(`feature/TM-41-login-form`, `tm-41`), the hook adds the key to the commit
message, unless the message names it already:

```text
Validate the login form

Task: TM-41
```

- `glyphkeel git install-hooks --prefix` puts it before the subject instead
  (`TM-41 Validate the login form`); `--trailer Refs` changes the trailer's name.
  Both are kept in the repository's git configuration as `glyphkeel.keyStyle`
  and `glyphkeel.trailer`.
- A merge's message is left as git wrote it. A squash and an amended commit get
  the key when their message doesn't have it yet.
- A message with nothing but git's comments and white space stays as it is,
  so git still aborts the empty commit as usual.
- The hook never stops a commit: if Glyphkeel can't run (the workspace is
  locked, say), the message stays as it is and git shows a warning.
- `--scan` also installs a `post-commit` hook that reads each new commit into
  the workspace, so the task shows it at once.
- A hook you already had keeps running first, with the same arguments, and its
  failure still stops the commit. It is kept as `prepare-commit-msg.glyphkeel-chained`.
  With `--force` it is set aside as `prepare-commit-msg.glyphkeel-backup` instead,
  and no longer runs.
- Every script Glyphkeel writes is marked as Glyphkeel's in its first lines.
  `glyphkeel git uninstall-hooks` removes only those, and puts back the hooks
  they set aside.

The hooks are written to the folder git runs hooks from (`core.hooksPath`, else
the repository's `.git/hooks`). On Windows, Git for Windows runs them with its
own shell.

## Starting and finishing work

```sh
glyphkeel start TM-41
```

inside a repository:

1. creates the task's branch from the branch name template and switches to it,
   or switches to it when it exists;
2. moves the task to the project's first in-progress status (status rules
   apply: a rule that refuses stops everything, and no branch is made);
3. starts the timer on the task, stopping and logging a timer that runs on
   another task, as the app does.

The status and the timer are one change: Undo, or `glyphkeel revert`, takes
both back. Uncommitted changes stop `start` before anything happens; `--stash`
puts them aside on git's stash, `--keep` takes them along. `--no-branch`,
`--no-status` and `--no-timer` leave out a part, and `--status Review` moves the
task elsewhere. Nothing ever touches a remote.

```sh
glyphkeel done                  # stop the timer, move the task to Done
glyphkeel done --status Review  # or to another status
glyphkeel done --switch-back    # and switch back to the default branch
glyphkeel stop                  # only stop the timer (with --status, move it too)
```

Without a key, `done` and `stop` take the task the branch checked out names.

### Branch names

The template is the repository's `glyphkeel.branchTemplate` git setting, else
the project's **Branch names** in its Git settings (`glyphkeel git
branch-template TM --template …`), else `{type}/{key}-{slug}`:

| Placeholder | Becomes |
|---|---|
| `{key}` | the task key, `TM-41` (every template needs it) |
| `{type}` | the task type as a slug, `feature` |
| `{slug}` | the title, short, in ASCII: `login-form` |
| `{project}` | the project key, `TM` |
| `{number}` | the task number, `41` |

Accents are dropped (`Über` becomes `uber`), and the name is kept within git's
rules for branch names. **Copy branch name** in the task menu copies the same
name the command makes, from the project's template (a repository's own `glyphkeel.branchTemplate` is only read by the command).

## Agents

Agents work in checkouts of their own, so their tools leave git out:

- `start_task` claims the task for the agent's session and moves it into
  progress, in one change, and returns the `branch` name to use;
- `finish_task` moves the task to Done, or to `status`;
- neither ever starts, stops or takes over the timer: it is yours;
- `list_commits` lists a task's commits and branches, with their links;
- `scan_repositories` reads new commits; `get_git_settings` shows what is
  linked.

## Automation: a commit that names the task

An automation rule can start with **A commit names the task**: a scan found a
new commit whose message names the task, after one of the rule's words when it
has any (`fixes TM-41`, `Closes: TM-41`). With the action **Move to status**
Done, `fixes TM-41` in a commit message closes the task. A repository's first
scan and commits older than the rule set nothing off, so linking a repository
with a long history doesn't move old tasks. See
[Automation rules](automation.md).
