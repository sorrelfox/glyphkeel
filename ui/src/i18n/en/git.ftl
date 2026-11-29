# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Glyphkeel contributors
#
# Working with git: the repositories linked to a project, the commits that
# name a task, and links to a repository's web pages. Forge names
# (Forgejo, Gitea, GitLab, GitHub) are product names and stay as they are.

project-settings-git = Git

## Project settings › Git

git-repositories = Repositories
git-repositories-about = Git repositories on this computer: the commits whose messages name a task's key show with the task. They are read with git here; nothing is fetched or pushed. Each repository's folder is this computer's own setting: on another computer, choose it again there.
git-repositories-none = No repository is linked yet.
git-add-repository = Add a repository…
git-repository-path = The repository's folder
git-change-folder = Change folder…
git-choose-folder = Choose its folder…
git-folder-not-here = No folder on this computer
git-remove-repository = Unlink { $name }
git-repository-removed = Unlinked the repository; the commits read from it are forgotten.
git-not-scanned = Not read yet.
git-scanned =
    { $count ->
        [one] Read { $time }: one commit names tasks.
       *[other] Read { $time }: { $count } commits name tasks.
    }
git-scan-failed = The last scan failed: { $error }
git-scan-now = Scan now
# A toast, once a session, when the window comes to the front and git isn't
# installed; the scan is not tried again until the app starts again.
git-missing-toast = Commits can't be read: git isn't installed.
git-missing-toast-detail = Install git, then choose Scan now in the project's Git settings.
git-web-kind = Web home
git-web-address = The repository's web address
# A hint in the empty field: what the address looks like.
git-web-address-placeholder = Its address on the host, owner and repository included
git-web-suggested = Its origin remote suggests { $base }.
git-web-use-suggested = Use it
git-host-none = None
git-host-forgejo = Forgejo
git-host-gitea = Gitea
git-host-gitlab = GitLab
git-host-github = GitHub
git-branch-template = Branch names
git-branch-template-help = The template of the task branches that glyphkeel start makes and Copy branch name copies: {"{"}key{"}"} (the task key) and any of {"{"}type{"}"}, {"{"}slug{"}"} (the title), {"{"}project{"}"} and {"{"}number{"}"}. Empty: {"{"}type{"}"}/{"{"}key{"}"}-{"{"}slug{"}"}.
# The title of an imagined task, for the example of a branch name.
git-template-example-title = Login form
git-branch-template-example = For example: { $branch }
git-template-changed = Changed the branch name template.

## The task panel: commits that name the task

git-commits-title = Commits
git-commits-list = Commits that name the task
git-branches-list = The task's branches
git-commits-none = No commit names this task yet.
git-commit-by = { $author }, { $time }
git-copy-hash = Copy the hash { $hash }
git-hash-copied = Copied { $hash }.
git-open-commit = Commit
git-open-branch = Branch
git-compare = Compare
git-pull = PR #{ $number }
git-copy-link-of = Copy the link: { $what }
git-link-copied = Copied the link.
git-copy-failed = Couldn't copy to the clipboard.
git-branch-not-yet = not made yet
git-open-folder = Open the folder of { $name }

## The task menu

git-copy-branch = Copy branch name
git-branch-copied = Copied { $branch }.
git-open-branch-in = Open the branch in { $host }

## Activity

activity-entity-repository = Repository
activity-entity-git_settings = Git setting
