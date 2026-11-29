-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- Local git repositories linked to projects, and the commits in them that
-- mention tasks.
--
-- A project may link several repositories, each with a name and a web home
-- (the kind of forge and the repository's address there) that links are
-- built from. The folder of a repository is not kept here: it belongs to
-- one computer and lives in that person's own settings, so another
-- computer, or a workspace imported from an archive, never reads it. The
-- link is history's `record` field of entity `repository`, so linking,
-- changing and unlinking can be undone. A
-- project's branch name template is history's `branch_template` field of
-- entity `git_settings`, by the project's ID.
--
-- Everything else here is what scans read from the repositories, outside
-- history: when each was scanned and what it suggested (its default
-- branch, the address its origin remote names), the tip of every local
-- branch then, and the commits whose messages mention task keys, with the
-- branches they are on and the keys they name. Only messages and
-- metadata are kept, never code. It all goes when the repository is
-- unlinked, and a scan reads it again.
--
-- Automation rules get the trigger `commit_mentioned`: a scan found a new
-- commit that mentions the task. As in version 19, the list of allowed
-- trigger kinds is widened where the table definition is kept; every
-- existing row stays valid.

PRAGMA writable_schema = ON;

UPDATE sqlite_schema
   SET sql = replace(sql, '''schedule''))', '''schedule'', ''commit_mentioned''))')
 WHERE type = 'table' AND name = 'automation_rules';

PRAGMA writable_schema = RESET;

CREATE TABLE git_settings (
  project_id      BLOB PRIMARY KEY REFERENCES projects (id) ON DELETE CASCADE,
  branch_template TEXT NOT NULL CHECK (length(branch_template) BETWEEN 1 AND 200)
) STRICT;

CREATE TABLE repositories (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 200),
  web_kind        TEXT CHECK (web_kind IN ('forgejo', 'gitea', 'gitlab', 'github')),
  web_base        TEXT CHECK (web_base IS NULL OR web_base GLOB 'http*://*'),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL,
  CHECK ((web_kind IS NULL) = (web_base IS NULL))
) STRICT;

CREATE INDEX repositories_project ON repositories (project_id, created_at);

CREATE TABLE repository_scans (
  repository_id   BLOB PRIMARY KEY REFERENCES repositories (id) ON DELETE CASCADE,
  scanned_at      INTEGER,
  default_branch  TEXT,
  origin_base     TEXT,
  error           TEXT
) STRICT;

CREATE TABLE repository_branches (
  repository_id   BLOB NOT NULL REFERENCES repositories (id) ON DELETE CASCADE,
  name            TEXT NOT NULL,
  tip             TEXT NOT NULL,
  PRIMARY KEY (repository_id, name)
) STRICT, WITHOUT ROWID;

CREATE TABLE commits (
  repository_id   BLOB NOT NULL REFERENCES repositories (id) ON DELETE CASCADE,
  hash            TEXT NOT NULL CHECK (length(hash) BETWEEN 40 AND 64),
  subject         TEXT NOT NULL,
  message         TEXT NOT NULL,
  author_name     TEXT NOT NULL,
  committed_at    INTEGER NOT NULL,
  found_at        INTEGER NOT NULL,
  position        INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (repository_id, hash)
) STRICT, WITHOUT ROWID;

CREATE INDEX commits_hash ON commits (hash);

CREATE TABLE commit_branches (
  repository_id   BLOB NOT NULL,
  hash            TEXT NOT NULL,
  branch          TEXT NOT NULL,
  PRIMARY KEY (repository_id, hash, branch),
  FOREIGN KEY (repository_id, hash) REFERENCES commits (repository_id, hash) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE INDEX commit_branches_branch ON commit_branches (repository_id, branch);

CREATE TABLE commit_tasks (
  repository_id   BLOB NOT NULL,
  hash            TEXT NOT NULL,
  task_key        TEXT NOT NULL,
  task_id         BLOB REFERENCES tasks (id) ON DELETE SET NULL,
  PRIMARY KEY (repository_id, hash, task_key),
  FOREIGN KEY (repository_id, hash) REFERENCES commits (repository_id, hash) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE INDEX commit_tasks_task ON commit_tasks (task_id) WHERE task_id IS NOT NULL;
