-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- A Glyphkeel workspace written by glyphkeel 0.1.15.
-- release: 0.1.15
-- schema: 31
-- Made by `cargo xtask migration-samples`. Never edit or regenerate it:
-- it stands for the workspaces this release left on people's disks.
PRAGMA foreign_keys = OFF;
BEGIN;
CREATE TABLE meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
) STRICT;
CREATE TABLE settings (
  key        TEXT PRIMARY KEY,
  value      TEXT NOT NULL CHECK (json_valid(value)),
  updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE agent_sessions (
  id             BLOB PRIMARY KEY CHECK (length(id) = 16),
  client_id      TEXT,
  client_version TEXT,
  display_name   TEXT NOT NULL,
  profile        TEXT NOT NULL CHECK (profile IN ('read-only', 'standard', 'full')),
  scope_project  BLOB,
  pid            INTEGER,
  started_at     INTEGER NOT NULL,
  last_seen_at   INTEGER NOT NULL,
  ended_at       INTEGER,
  reads          INTEGER NOT NULL DEFAULT 0,
  writes         INTEGER NOT NULL DEFAULT 0
, rate_limited INTEGER NOT NULL DEFAULT 0) STRICT;
CREATE TABLE projects (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  parent_id       BLOB REFERENCES projects (id),
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  key             TEXT NOT NULL UNIQUE
                  CHECK (length(key) BETWEEN 2 AND 10 AND key GLOB '[A-Z]*'
                         AND key NOT GLOB '*[^A-Z0-9]*'),
  name            TEXT NOT NULL CHECK (name <> ''),
  name_fold       TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '' CHECK (octet_length(description) <= 1048576),
  description_rev BLOB,
  hue             TEXT NOT NULL,
  icon            TEXT,
  state           TEXT NOT NULL DEFAULT 'active' CHECK (state IN ('active', 'archived')),
  modules         TEXT NOT NULL CHECK (json_valid(modules)),
  next_number     INTEGER NOT NULL DEFAULT 1 CHECK (next_number >= 1),
  created_at      INTEGER NOT NULL,
  updated_at      INTEGER NOT NULL,
  deleted_at      INTEGER,
  deleted_group   BLOB
, agent_rules TEXT
    CHECK (agent_rules IS NULL OR (json_valid(agent_rules) AND json_type(agent_rules) = 'object')), folder_id BLOB REFERENCES project_folders (id), auto_schedule INTEGER NOT NULL DEFAULT 0
  CHECK (auto_schedule IN (0, 1)), work_days TEXT) STRICT;
CREATE TABLE project_key_aliases (
  key        TEXT PRIMARY KEY,
  project_id BLOB NOT NULL REFERENCES projects (id)
) STRICT;
CREATE TABLE statuses (
  id         BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id BLOB NOT NULL REFERENCES projects (id),
  name       TEXT NOT NULL CHECK (name <> ''),
  name_fold  TEXT NOT NULL,
  category   TEXT NOT NULL CHECK (category IN ('todo', 'in_progress', 'done', 'cancelled')),
  hue        TEXT NOT NULL,
  rank       TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  wip_limit  INTEGER CHECK (wip_limit IS NULL OR wip_limit > 0), rules TEXT
    CHECK (rules IS NULL OR (json_valid(rules) AND json_type(rules) = 'object')), wip_min INTEGER CHECK (wip_min IS NULL OR wip_min > 0),
  UNIQUE (project_id, name_fold)
) STRICT;
CREATE TABLE labels (
  id         BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id BLOB NOT NULL REFERENCES projects (id),
  name       TEXT NOT NULL CHECK (name <> ''),
  name_fold  TEXT NOT NULL,
  hue        TEXT NOT NULL,
  rank       TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  UNIQUE (project_id, name_fold)
) STRICT;
CREATE TABLE tasks (
  id                BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id        BLOB NOT NULL REFERENCES projects (id),
  number            INTEGER NOT NULL CHECK (number >= 1),
  title             TEXT NOT NULL CHECK (length(title) BETWEEN 1 AND 500),
  title_fold        TEXT NOT NULL,
  description       TEXT NOT NULL DEFAULT '' CHECK (octet_length(description) <= 1048576),
  description_rev   BLOB,
  status_id         BLOB NOT NULL REFERENCES statuses (id),
  status_entered_at INTEGER NOT NULL,
  type_id           BLOB NOT NULL REFERENCES task_types (id),
  priority          INTEGER NOT NULL DEFAULT 0 CHECK (priority BETWEEN 0 AND 4),
  parent_id         BLOB REFERENCES tasks (id),
  rank              TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  start_date        TEXT CHECK (start_date IS NULL
                                OR start_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  due_date          TEXT CHECK (due_date IS NULL
                                OR due_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  estimate_min      INTEGER CHECK (estimate_min IS NULL OR estimate_min >= 0),
  progress_override INTEGER CHECK (progress_override IS NULL
                                   OR progress_override BETWEEN 0 AND 100),
  checklist_done    INTEGER NOT NULL DEFAULT 0,
  checklist_total   INTEGER NOT NULL DEFAULT 0,
  spent_min         INTEGER NOT NULL DEFAULT 0 CHECK (spent_min >= 0),
  claim_session     BLOB,
  claim_name        TEXT,
  claim_until       INTEGER,
  created_at        INTEGER NOT NULL,
  created_by_kind   TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name   TEXT NOT NULL,
  edited_at         INTEGER NOT NULL,
  updated_at        INTEGER NOT NULL,
  closed_at         INTEGER,
  deleted_at        INTEGER,
  deleted_group     BLOB,
  version           INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1), subtask_rank TEXT
  CHECK (subtask_rank IS NULL OR (subtask_rank <> '' AND subtask_rank NOT GLOB '*[^0-9a-z]*')), fix_version_id BLOB CHECK (fix_version_id IS NULL
                                                     OR length(fix_version_id) = 16), series_id BLOB
    CHECK (series_id IS NULL OR length(series_id) = 16), cover_id BLOB CHECK (cover_id IS NULL OR length(cover_id) = 16), sprint_id BLOB CHECK (sprint_id IS NULL OR length(sprint_id) = 16), schedule_pinned INTEGER NOT NULL DEFAULT 0
  CHECK (schedule_pinned IN (0, 1)),
  UNIQUE (project_id, number),
  CHECK (start_date IS NULL OR due_date IS NULL OR start_date <= due_date),
  CHECK (checklist_done BETWEEN 0 AND checklist_total),
  CHECK ((claim_session IS NULL) = (claim_until IS NULL)),
  CHECK (parent_id IS NULL OR parent_id <> id)
) STRICT;
CREATE TABLE task_key_aliases (
  project_key TEXT NOT NULL,
  number      INTEGER NOT NULL,
  task_id     BLOB NOT NULL REFERENCES tasks (id),
  PRIMARY KEY (project_key, number)
) STRICT;
CREATE TABLE task_labels (
  task_id  BLOB NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
  label_id BLOB NOT NULL REFERENCES labels (id) ON DELETE CASCADE,
  PRIMARY KEY (task_id, label_id)
) STRICT;
CREATE TABLE task_relations (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  from_task       BLOB NOT NULL REFERENCES tasks (id),
  to_task         BLOB NOT NULL REFERENCES tasks (id),
  kind            TEXT NOT NULL CHECK (kind IN ('blocks', 'relates', 'duplicates', 'clones')),
  lag_days        INTEGER,
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  UNIQUE (from_task, to_task, kind),
  CHECK (from_task <> to_task),
  CHECK (kind <> 'relates' OR from_task < to_task),
  CHECK (lag_days IS NULL OR kind = 'blocks')
) STRICT;
CREATE TABLE comments (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  task_id       BLOB NOT NULL REFERENCES tasks (id),
  body          TEXT NOT NULL CHECK (octet_length(body) <= 262144),
  reply_to      BLOB REFERENCES comments (id),
  actor_kind    TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name    TEXT NOT NULL,
  session_id    BLOB,
  via           TEXT NOT NULL CHECK (via IN ('app', 'cli', 'mcp')),
  created_at    INTEGER NOT NULL,
  edited_at     INTEGER,
  deleted_at    INTEGER,
  deleted_group BLOB,
  version       INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1)
) STRICT;
CREATE TABLE comment_revisions (
  id         BLOB PRIMARY KEY CHECK (length(id) = 16),
  comment_id BLOB NOT NULL REFERENCES comments (id),
  body       TEXT NOT NULL,
  actor_kind TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name TEXT NOT NULL,
  created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE text_revisions (
  id          BLOB PRIMARY KEY CHECK (length(id) = 16),
  owner_kind  TEXT NOT NULL CHECK (owner_kind IN ('task', 'project')),
  owner_id    BLOB NOT NULL,
  body        TEXT NOT NULL,
  base_rev    BLOB,
  kind        TEXT NOT NULL CHECK (kind IN ('normal', 'merged', 'conflict', 'restored', 'resolved')),
  message     TEXT,
  actor_kind  TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name  TEXT NOT NULL,
  session_id  BLOB,
  created_at  INTEGER NOT NULL,
  resolved_at INTEGER
) STRICT;
CREATE TABLE time_entries (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  task_id       BLOB NOT NULL REFERENCES tasks (id),
  work_date     TEXT NOT NULL CHECK (work_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  minutes       INTEGER NOT NULL CHECK (minutes > 0),
  note          TEXT NOT NULL DEFAULT '',
  activity      TEXT,
  actor_kind    TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name    TEXT NOT NULL,
  session_id    BLOB,
  created_at    INTEGER NOT NULL,
  edited_at     INTEGER,
  deleted_at    INTEGER,
  deleted_group BLOB,
  version       INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1)
, work_kind_id BLOB
    CHECK (work_kind_id IS NULL OR length(work_kind_id) = 16)) STRICT;
CREATE TABLE timer (
  id         INTEGER PRIMARY KEY CHECK (id = 1),
  task_id    BLOB NOT NULL REFERENCES tasks (id),
  started_at INTEGER NOT NULL,
  actor_kind TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name TEXT NOT NULL
, running_since INTEGER, elapsed_ms INTEGER NOT NULL DEFAULT 0 CHECK (elapsed_ms >= 0), note TEXT NOT NULL DEFAULT '', reminded_at INTEGER, work_kind_id BLOB
    CHECK (work_kind_id IS NULL OR length(work_kind_id) = 16)) STRICT;
CREATE TABLE reminder_log (
  task_id  BLOB NOT NULL,
  due_date TEXT NOT NULL,
  fired_at INTEGER NOT NULL,
  PRIMARY KEY (task_id, due_date)
) STRICT;
CREATE TABLE blobs (
  sha256     TEXT PRIMARY KEY CHECK (length(sha256) = 64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
  size       INTEGER NOT NULL CHECK (size >= 0),
  created_at INTEGER NOT NULL
) STRICT;
CREATE TABLE attachments (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  owner_kind    TEXT NOT NULL CHECK (owner_kind IN ('task', 'comment', 'wiki_page', 'project')),
  owner_id      BLOB NOT NULL,
  file_name     TEXT NOT NULL CHECK (file_name <> ''),
  mime          TEXT NOT NULL,
  size          INTEGER NOT NULL CHECK (size >= 0),
  sha256        TEXT NOT NULL REFERENCES blobs (sha256),
  width         INTEGER,
  height        INTEGER,
  actor_kind    TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name    TEXT NOT NULL,
  created_at    INTEGER NOT NULL,
  deleted_at    INTEGER,
  deleted_group BLOB
, version_id BLOB
  CHECK (version_id IS NULL OR length(version_id) = 16)) STRICT;
CREATE TABLE saved_views (
  id          BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id  BLOB REFERENCES projects (id),
  view_kind   TEXT NOT NULL CHECK (view_kind IN ('list', 'board', 'gantt', 'calendar')),
  name        TEXT NOT NULL CHECK (name <> ''),
  description TEXT NOT NULL DEFAULT '',
  query       TEXT NOT NULL,
  columns     TEXT CHECK (columns IS NULL OR json_valid(columns)),
  sort        TEXT CHECK (sort IS NULL OR json_valid(sort)),
  group_by    TEXT CHECK (group_by IS NULL OR json_valid(group_by)),
  totals      TEXT CHECK (totals IS NULL OR json_valid(totals)),
  options     TEXT CHECK (options IS NULL OR json_valid(options)),
  is_default  INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
  rank        TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL
) STRICT;
CREATE TABLE view_settings (
  scope      TEXT NOT NULL,
  view_kind  TEXT NOT NULL,
  settings   TEXT NOT NULL CHECK (json_valid(settings)),
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (scope, view_kind)
) STRICT;
CREATE TABLE activity (
  seq         INTEGER PRIMARY KEY AUTOINCREMENT,
  group_id    BLOB NOT NULL,
  at          INTEGER NOT NULL,
  op          TEXT NOT NULL,
  actor_kind  TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name  TEXT NOT NULL,
  via         TEXT NOT NULL CHECK (via IN ('app', 'cli', 'mcp')),
  session_id  BLOB,
  project_id  BLOB,
  entity_kind TEXT NOT NULL,
  entity_id   BLOB NOT NULL,
  changes     TEXT NOT NULL CHECK (json_valid(changes)),
  inverse     TEXT CHECK (inverse IS NULL OR json_valid(inverse)),
  reverted_by BLOB
) STRICT;
CREATE TABLE search_docs (
  docid      INTEGER PRIMARY KEY,
  kind       TEXT NOT NULL CHECK (kind IN ('task', 'comment', 'wiki', 'file')),
  entity_id  BLOB NOT NULL,
  task_id    BLOB,
  project_id BLOB NOT NULL,
  title      TEXT NOT NULL,
  body       TEXT NOT NULL,
  updated_at INTEGER NOT NULL,
  UNIQUE (kind, entity_id)
) STRICT;
CREATE VIRTUAL TABLE fts_words USING fts5 (
  title, body, content = 'search_docs', content_rowid = 'docid',
  tokenize = 'porter unicode61 remove_diacritics 2'
);
CREATE VIRTUAL TABLE fts_grams USING fts5 (
  title, body, content = 'search_docs', content_rowid = 'docid',
  tokenize = 'trigram remove_diacritics 1'
);
CREATE TABLE wiki_pages (
  id             BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id     BLOB NOT NULL REFERENCES projects (id),
  parent_id      BLOB REFERENCES wiki_pages (id),
  rank           TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  title          TEXT NOT NULL CHECK (title <> ''),
  title_fold     TEXT NOT NULL,
  slug           TEXT NOT NULL CHECK (slug <> ''),
  current_rev    BLOB,
  is_agent_brief INTEGER NOT NULL DEFAULT 0 CHECK (is_agent_brief IN (0, 1)),
  created_at     INTEGER NOT NULL,
  updated_at     INTEGER NOT NULL,
  deleted_at     INTEGER,
  deleted_group  BLOB, is_home INTEGER NOT NULL DEFAULT 0 CHECK (is_home IN (0, 1)), is_template INTEGER NOT NULL DEFAULT 0
    CHECK (is_template IN (0, 1)),
  UNIQUE (project_id, slug)
) STRICT;
CREATE TABLE wiki_revisions (
  id         BLOB PRIMARY KEY CHECK (length(id) = 16),
  page_id    BLOB NOT NULL REFERENCES wiki_pages (id),
  body       TEXT NOT NULL CHECK (octet_length(body) <= 1048576),
  base_rev   BLOB,
  kind       TEXT NOT NULL CHECK (kind IN ('normal', 'merged', 'conflict', 'restored', 'resolved')),
  message    TEXT,
  actor_kind TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name TEXT NOT NULL,
  session_id BLOB,
  created_at INTEGER NOT NULL
, resolved_at INTEGER) STRICT;
CREATE TABLE wiki_redirects (
  project_id BLOB NOT NULL,
  slug       TEXT NOT NULL,
  page_id    BLOB NOT NULL REFERENCES wiki_pages (id),
  PRIMARY KEY (project_id, slug)
) STRICT;
CREATE TABLE request_log (
  op         TEXT NOT NULL,
  caller     TEXT NOT NULL,
  request_id TEXT NOT NULL CHECK (request_id <> ''),
  output     TEXT NOT NULL CHECK (json_valid(output)),
  at         INTEGER NOT NULL,
  PRIMARY KEY (op, caller, request_id)
) STRICT;
CREATE TABLE "reminders" (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  task_id         BLOB NOT NULL UNIQUE REFERENCES tasks (id),
  remind_at       INTEGER,
  days_before_due INTEGER CHECK (days_before_due IS NULL OR days_before_due BETWEEN 0 AND 365),
  time_of_day     INTEGER CHECK (time_of_day IS NULL OR time_of_day BETWEEN 0 AND 1439),
  note            TEXT NOT NULL DEFAULT '' CHECK (length(note) <= 500),
  actor_kind      TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name      TEXT NOT NULL,
  created_at      INTEGER NOT NULL,
  acked_at        INTEGER,
  acked_moment    INTEGER,
  CHECK ((remind_at IS NULL) <> (days_before_due IS NULL)),
  CHECK (time_of_day IS NULL OR days_before_due IS NOT NULL),
  CHECK ((acked_at IS NULL) = (acked_moment IS NULL))
) STRICT;
CREATE TABLE "drafts" (
  actor_kind TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent', 'automation')),
  actor_name TEXT NOT NULL,
  owner_kind TEXT NOT NULL CHECK (owner_kind IN
               ('task', 'comment', 'new_comment', 'project', 'wiki_page', 'new_wiki_page')),
  owner_id   BLOB NOT NULL CHECK (length(owner_id) = 16),
  title      TEXT,
  body       TEXT NOT NULL,
  base_rev   BLOB,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (actor_kind, actor_name, owner_kind, owner_id)
) STRICT;
CREATE TABLE text_links (
  source_kind TEXT NOT NULL CHECK (source_kind IN ('wiki', 'task', 'comment')),
  source_id   BLOB NOT NULL CHECK (length(source_id) = 16),
  -- The order of first mention in the text, from 0.
  position    INTEGER NOT NULL CHECK (position >= 0),
  target_kind TEXT NOT NULL CHECK (target_kind IN ('wiki', 'task')),
  -- The page name or task key as written.
  target      TEXT NOT NULL CHECK (target <> ''),
  -- The heading of a page link, if it names one.
  heading     TEXT,
  -- Page links: the name folded for comparison and as a slug; for
  -- `KEY:Page`, the same of `Page`. Empty for task links.
  name_fold   TEXT NOT NULL DEFAULT '',
  name_slug   TEXT NOT NULL DEFAULT '',
  tail_fold   TEXT NOT NULL DEFAULT '',
  tail_slug   TEXT NOT NULL DEFAULT '',
  -- Task links: the number of the key.
  task_number INTEGER,
  PRIMARY KEY (source_kind, source_id, position)
) STRICT;
CREATE TABLE custom_fields (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id    BLOB REFERENCES projects (id) ON DELETE CASCADE,
  name          TEXT NOT NULL CHECK (name <> ''),
  name_fold     TEXT NOT NULL,
  -- The name queries use after `cf.`: folded, words joined by hyphens.
  query_name    TEXT NOT NULL CHECK (query_name <> ''),
  kind          TEXT NOT NULL CHECK (kind IN ('text', 'markdown', 'integer', 'decimal', 'date',
                                              'boolean', 'select', 'multi_select', 'url')),
  options       TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(options) AND json_type(options) = 'array'),
  default_value TEXT CHECK (default_value IS NULL OR json_valid(default_value)),
  type_names    TEXT NOT NULL DEFAULT '[]'
                CHECK (json_valid(type_names) AND json_type(type_names) = 'array'),
  required      INTEGER NOT NULL DEFAULT 0 CHECK (required IN (0, 1)),
  rank          TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at    INTEGER NOT NULL
) STRICT;
CREATE TABLE custom_values (
  task_id  BLOB NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
  field_id BLOB NOT NULL REFERENCES custom_fields (id) ON DELETE CASCADE,
  value    ANY NOT NULL CHECK (typeof(value) IN ('text', 'integer', 'real')),
  PRIMARY KEY (task_id, field_id, value)
) STRICT, WITHOUT ROWID;
CREATE TABLE versions (
  id          BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id  BLOB NOT NULL REFERENCES projects (id),
  name        TEXT NOT NULL CHECK (name <> '' AND length(name) <= 100),
  name_fold   TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '' CHECK (length(description) <= 4000),
  status      TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'locked', 'closed')),
  start_date  TEXT CHECK (start_date IS NULL
                          OR start_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  due_date    TEXT CHECK (due_date IS NULL
                          OR due_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  sharing     TEXT NOT NULL DEFAULT 'none' CHECK (sharing IN ('none', 'descendants')),
  rank        TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL,
  UNIQUE (project_id, name_fold),
  CHECK (start_date IS NULL OR due_date IS NULL OR start_date <= due_date)
) STRICT;
CREATE TABLE task_series (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB NOT NULL REFERENCES projects (id),
  rule            TEXT NOT NULL CHECK (json_valid(rule)),
  pattern         TEXT NOT NULL CHECK (json_valid(pattern)),
  current_task    BLOB CHECK (current_task IS NULL OR length(current_task) = 16),
  next_date       TEXT CHECK (next_date IS NULL
                              OR next_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  made            INTEGER NOT NULL DEFAULT 1 CHECK (made >= 0),
  ended_at        INTEGER,
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL
) STRICT;
CREATE TABLE templates (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB REFERENCES projects (id),
  kind            TEXT NOT NULL CHECK (kind IN ('task', 'project')),
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  name_fold       TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '' CHECK (length(description) <= 1000),
  content         TEXT NOT NULL CHECK (json_valid(content)
                                       AND octet_length(content) <= 4194304),
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL,
  CHECK ((kind = 'task') = (project_id IS NOT NULL))
) STRICT;
CREATE TABLE work_kinds (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60),
  name_fold       TEXT NOT NULL UNIQUE,
  archived_at     INTEGER,
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL
) STRICT;
CREATE TABLE task_types (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB NOT NULL REFERENCES projects (id),
  name            TEXT NOT NULL CHECK (name <> ''),
  name_fold       TEXT NOT NULL,
  glyph           TEXT NOT NULL
                  CHECK (glyph IN ('task', 'bug', 'feature', 'milestone', 'epic', 'story')),
  hue             TEXT NOT NULL,
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  is_default      INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0, 1)),
  due_offset_days INTEGER CHECK (due_offset_days IS NULL OR due_offset_days BETWEEN 0 AND 3650),
  UNIQUE (project_id, name_fold)
) STRICT;
CREATE TABLE sprints (
  id           BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id   BLOB NOT NULL REFERENCES projects (id),
  name         TEXT NOT NULL CHECK (name <> '' AND length(name) <= 100),
  name_fold    TEXT NOT NULL,
  goal         TEXT NOT NULL DEFAULT '' CHECK (length(goal) <= 4000),
  state        TEXT NOT NULL DEFAULT 'planned' CHECK (state IN ('planned', 'active', 'closed')),
  start_date   TEXT CHECK (start_date IS NULL
                           OR start_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  end_date     TEXT CHECK (end_date IS NULL
                           OR end_date GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
  started_at   INTEGER,
  completed_at INTEGER,
  rank         TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at   INTEGER NOT NULL,
  updated_at   INTEGER NOT NULL,
  UNIQUE (project_id, name_fold),
  CHECK (start_date IS NULL OR end_date IS NULL OR start_date <= end_date)
) STRICT;
CREATE TABLE automation_rules (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB REFERENCES projects (id),
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  name_fold       TEXT NOT NULL,
  enabled         INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
  trigger_kind    TEXT NOT NULL CHECK (trigger_kind IN ('task_created', 'field_changed',
                    'moved_to_status', 'comment_added', 'due_date_reached', 'overdue',
                    'schedule', 'commit_mentioned')),
  definition      TEXT NOT NULL CHECK (json_valid(definition)
                                       AND octet_length(definition) <= 262144),
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL,
  updated_by_kind TEXT NOT NULL CHECK (updated_by_kind IN ('user', 'agent', 'automation')),
  scheduled_at    INTEGER,
  window_start    INTEGER,
  window_runs     INTEGER NOT NULL DEFAULT 0 CHECK (window_runs >= 0)
) STRICT;
CREATE TABLE automation_runs (
  id           BLOB PRIMARY KEY CHECK (length(id) = 16),
  rule_id      BLOB NOT NULL CHECK (length(rule_id) = 16),
  rule_name    TEXT NOT NULL,
  at           INTEGER NOT NULL,
  result       TEXT NOT NULL CHECK (result IN ('done', 'failed', 'limited')),
  trigger_kind TEXT NOT NULL,
  task_id      BLOB CHECK (task_id IS NULL OR length(task_id) = 16),
  group_id     BLOB CHECK (group_id IS NULL OR length(group_id) = 16),
  changes      INTEGER NOT NULL DEFAULT 0 CHECK (changes >= 0),
  depth        INTEGER NOT NULL DEFAULT 0 CHECK (depth >= 0),
  error        TEXT CHECK (error IS NULL OR json_valid(error))
) STRICT;
CREATE TABLE automation_fired (
  rule_id  BLOB NOT NULL CHECK (length(rule_id) = 16),
  task_id  BLOB NOT NULL CHECK (length(task_id) = 16),
  mark     TEXT NOT NULL,
  fired_at INTEGER NOT NULL,
  PRIMARY KEY (rule_id, task_id, mark)
) STRICT, WITHOUT ROWID;
CREATE TABLE automation_notices (
  id       BLOB PRIMARY KEY CHECK (length(id) = 16),
  rule_id  BLOB NOT NULL CHECK (length(rule_id) = 16),
  task_id  BLOB NOT NULL CHECK (length(task_id) = 16),
  at       INTEGER NOT NULL,
  text     TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 2000),
  acked_at INTEGER
) STRICT;
CREATE TABLE dashboards (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB REFERENCES projects (id),
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  name_fold       TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '' CHECK (length(description) <= 1000),
  widgets         TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(widgets)
                                                    AND json_type(widgets) = 'array'
                                                    AND octet_length(widgets) <= 1048576),
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL
) STRICT;
CREATE TABLE project_folders (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  name_fold       TEXT NOT NULL UNIQUE,
  hue             TEXT,
  rank            TEXT NOT NULL CHECK (rank <> '' AND rank NOT GLOB '*[^0-9a-z]*'),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL
) STRICT;
CREATE TABLE personal_marks (
  person TEXT NOT NULL CHECK (length(person) BETWEEN 1 AND 100),
  mark   TEXT NOT NULL CHECK (mark IN ('digest_seen')),
  at     INTEGER NOT NULL,
  PRIMARY KEY (person, mark)
) STRICT, WITHOUT ROWID;
CREATE TABLE proposals (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  created_at      INTEGER NOT NULL,
  op              TEXT NOT NULL,
  input           TEXT NOT NULL,
  session_id      BLOB REFERENCES agent_sessions (id),
  agent_name      TEXT NOT NULL,
  profile         TEXT NOT NULL CHECK (profile IN ('read-only', 'standard', 'full')),
  project_scope   TEXT,
  project_id      BLOB,
  task_id         BLOB,
  summary         TEXT NOT NULL,
  previewed       INTEGER NOT NULL CHECK (previewed IN (0, 1)),
  preview         TEXT NOT NULL,
  request_key     TEXT UNIQUE,
  status          TEXT NOT NULL
                  CHECK (status IN ('pending', 'approving', 'approved', 'rejected')),
  claimed_at      INTEGER,
  last_error      TEXT,
  decided_at      INTEGER,
  decided_by_kind TEXT CHECK (decided_by_kind IN ('user', 'agent', 'automation')),
  decided_by_name TEXT,
  reason          TEXT,
  group_id        BLOB
) STRICT;
CREATE TABLE file_texts (
  sha256       TEXT PRIMARY KEY CHECK (length(sha256) = 64),
  version      INTEGER NOT NULL CHECK (version >= 0),
  outcome      TEXT NOT NULL CHECK (outcome IN ('text', 'none', 'unsupported')),
  reason       TEXT,
  text         TEXT NOT NULL DEFAULT '' CHECK (octet_length(text) <= 1048576),
  truncated    INTEGER NOT NULL DEFAULT 0 CHECK (truncated IN (0, 1)),
  extracted_at INTEGER NOT NULL
) STRICT;
CREATE TABLE baselines (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
  name            TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  name_fold       TEXT NOT NULL,
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL,
  updated_at      INTEGER NOT NULL,
  UNIQUE (project_id, name_fold)
) STRICT;
CREATE TABLE baseline_tasks (
  baseline_id     BLOB NOT NULL REFERENCES baselines (id) ON DELETE CASCADE,
  task_id         BLOB NOT NULL CHECK (length(task_id) = 16),
  task_key        TEXT NOT NULL,
  title           TEXT NOT NULL,
  start_date      TEXT,
  due_date        TEXT,
  milestone       INTEGER NOT NULL DEFAULT 0 CHECK (milestone IN (0, 1)),
  PRIMARY KEY (baseline_id, task_id),
  CHECK (start_date IS NOT NULL OR due_date IS NOT NULL)
) STRICT, WITHOUT ROWID;
CREATE TABLE calendar_feeds (
  id           BLOB PRIMARY KEY CHECK (length(id) = 16),
  actor_kind   TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent')),
  actor_name   TEXT NOT NULL,
  name         TEXT NOT NULL CHECK (name <> '' AND length(name) <= 100),
  query        TEXT NOT NULL CHECK (length(query) <= 2000),
  options      TEXT NOT NULL CHECK (json_valid(options)),
  folder       TEXT,
  file_name    TEXT NOT NULL CHECK (file_name GLOB '*.ics' AND file_name NOT GLOB '*/*'),
  enabled      INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
  plaintext_ok INTEGER NOT NULL DEFAULT 0 CHECK (plaintext_ok IN (0, 1)),
  created_at   INTEGER NOT NULL,
  updated_at   INTEGER NOT NULL
) STRICT;
CREATE TABLE wiki_mirror_syncs (
  mirror_id   BLOB PRIMARY KEY CHECK (length(mirror_id) = 16),
  project_id  BLOB NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
  synced_at   INTEGER,
  sync_error  TEXT
) STRICT;
CREATE TABLE wiki_mirror_files (
  mirror_id     BLOB NOT NULL REFERENCES wiki_mirror_syncs (mirror_id) ON DELETE CASCADE,
  -- Relative to the folder, `/` between names.
  path          TEXT NOT NULL CHECK (path <> ''),
  -- A page's file names the page; an attached file names the attachment.
  page_id       BLOB CHECK (page_id IS NULL OR length(page_id) = 16),
  attachment_id BLOB CHECK (attachment_id IS NULL OR length(attachment_id) = 16),
  revision_id   BLOB CHECK (revision_id IS NULL OR length(revision_id) = 16),
  sha256        TEXT NOT NULL,
  size          INTEGER NOT NULL CHECK (size >= 0),
  -- Deleted outside, waiting for the person to confirm.
  missing       INTEGER NOT NULL DEFAULT 0 CHECK (missing IN (0, 1)),
  PRIMARY KEY (mirror_id, path),
  CHECK ((page_id IS NULL) <> (attachment_id IS NULL))
) STRICT, WITHOUT ROWID;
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
CREATE TABLE commit_branches (
  repository_id   BLOB NOT NULL,
  hash            TEXT NOT NULL,
  branch          TEXT NOT NULL,
  PRIMARY KEY (repository_id, hash, branch),
  FOREIGN KEY (repository_id, hash) REFERENCES commits (repository_id, hash) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
CREATE TABLE commit_tasks (
  repository_id   BLOB NOT NULL,
  hash            TEXT NOT NULL,
  task_key        TEXT NOT NULL,
  task_id         BLOB REFERENCES tasks (id) ON DELETE SET NULL,
  PRIMARY KEY (repository_id, hash, task_key),
  FOREIGN KEY (repository_id, hash) REFERENCES commits (repository_id, hash) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
CREATE TABLE attachment_versions (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  attachment_id BLOB NOT NULL REFERENCES attachments (id) ON DELETE CASCADE,
  number        INTEGER NOT NULL CHECK (number >= 1),
  mime          TEXT NOT NULL,
  size          INTEGER NOT NULL CHECK (size >= 0),
  sha256        TEXT NOT NULL REFERENCES blobs (sha256),
  width         INTEGER,
  height        INTEGER,
  actor_kind    TEXT NOT NULL CHECK (actor_kind IN ('user', 'agent')),
  actor_name    TEXT NOT NULL,
  created_at    INTEGER NOT NULL,
  deleted_at    INTEGER,
  deleted_group BLOB,
  UNIQUE (attachment_id, number)
) STRICT;
CREATE TABLE holidays (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB REFERENCES projects (id) ON DELETE CASCADE,
  day             TEXT NOT NULL CHECK (length(day) = 10),
  name            TEXT NOT NULL CHECK (length(name) <= 200),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL
) STRICT;
INSERT INTO "meta" VALUES('workspace_id','01a22753-b1b9-704d-91d4-23168d7d28e0');
INSERT INTO "meta" VALUES('created_at','1795956126137');
INSERT INTO "meta" VALUES('created_by_version','0.1.15');
INSERT INTO "projects" VALUES(x'01a22753b222704e95b6a858ba46c46b',NULL,'i','TM','Home tasks','home tasks','Things to do at home and in the garden.',x'01a22753b222775d802682ae0fa3f450','green','rocket','active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',5,1795956126242,1795956128314,NULL,NULL,NULL,NULL,0,NULL);
INSERT INTO "projects" VALUES(x'01a22753b27c76f38ae7cba8d188cc85',NULL,'i001','ACM','Acme website','acme website','',NULL,'blue',NULL,'active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',2,1795956126332,1795956126703,NULL,NULL,NULL,NULL,0,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b2227d508bc3e23497ebbbee',x'01a22753b222704e95b6a858ba46c46b','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b2227673ad707e198da5835a',x'01a22753b222704e95b6a858ba46c46b','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b22275959b92467d388b2850',x'01a22753b222704e95b6a858ba46c46b','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b222718ea08b5a13f68b3113',x'01a22753b222704e95b6a858ba46c46b','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b222731383f4280938aaa740',x'01a22753b222704e95b6a858ba46c46b','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b27c70f8813306e1dc8f8f1b',x'01a22753b27c76f38ae7cba8d188cc85','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b27c74389c376a167633c0a4',x'01a22753b27c76f38ae7cba8d188cc85','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b27c7b6480fd2157c77e7954',x'01a22753b27c76f38ae7cba8d188cc85','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b27c7012ac52a1475b49c38e',x'01a22753b27c76f38ae7cba8d188cc85','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a22753b27c76ae90708252beaf8428',x'01a22753b27c76f38ae7cba8d188cc85','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "labels" VALUES(x'01a22753b2c676aaa83997dd12911867',x'01a22753b222704e95b6a858ba46c46b','Urgent','urgent','red','i');
INSERT INTO "tasks" VALUES(x'01a22753b3107583af0b427bfb5a5659',x'01a22753b222704e95b6a858ba46c46b',1,'Plan the garden','plan the garden','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a22753b48676278f521a9d63640bda',x'01a22753b2227d508bc3e23497ebbbee',1795956126480,x'01a22753b222739cbbcb2f5879f06ff0',3,NULL,'i',NULL,'2026-12-01',120,NULL,1,2,135,NULL,NULL,NULL,1795956126480,'user','You',1795956128005,1795956128165,NULL,NULL,NULL,4,NULL,x'01a22753b81e7e77a8aed928a1cc6900',NULL,NULL,NULL,0);
INSERT INTO "tasks" VALUES(x'01a22753b35e75f09a7d3900918b76df',x'01a22753b222704e95b6a858ba46c46b',2,'Buy seeds','buy seeds','',NULL,x'01a22753b2227d508bc3e23497ebbbee',1795956126558,x'01a22753b222739cbbcb2f5879f06ff0',0,x'01a22753b3107583af0b427bfb5a5659','i001',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795956126558,'user','You',1795956126558,1795956126558,NULL,NULL,NULL,1,'i',NULL,NULL,NULL,NULL,0);
INSERT INTO "tasks" VALUES(x'01a22753b3a6763e9ca1ef9cf0bd60d0',x'01a22753b222704e95b6a858ba46c46b',3,'Fix the fence','fix the fence','',NULL,x'01a22753b222731383f4280938aaa740',1795956127159,x'01a22753b222739cbbcb2f5879f06ff0',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795956126630,'user','You',1795956127159,1795956127159,1795956127159,NULL,NULL,4,NULL,NULL,NULL,NULL,NULL,0);
INSERT INTO "tasks" VALUES(x'01a22753b3ef7540b0f0c61e4ecee4fd',x'01a22753b27c76f38ae7cba8d188cc85',1,'Launch the homepage','launch the homepage','Ship it **soon**.',x'01a22753b3ef7e42a3da7218c98ead47',x'01a22753b27c70f8813306e1dc8f8f1b',1795956126703,x'01a22753b27c7ff78816656cee81bdf4',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795956126703,'user','You',1795956126703,1795956126703,NULL,NULL,NULL,1,NULL,NULL,NULL,NULL,NULL,0);
INSERT INTO "tasks" VALUES(x'01a22753ba3a70adb487677cb6386b0d',x'01a22753b222704e95b6a858ba46c46b',4,'Water the plants','water the plants','',NULL,x'01a22753b2227d508bc3e23497ebbbee',1795956128314,x'01a22753b222739cbbcb2f5879f06ff0',0,NULL,'i002',NULL,'2026-12-02',NULL,NULL,0,0,0,NULL,NULL,NULL,1795956128314,'user','You',1795956128393,1795956128393,NULL,NULL,NULL,2,NULL,NULL,x'01a22753ba897971a803c7ede14f4d8b',NULL,NULL,0);
INSERT INTO "task_labels" VALUES(x'01a22753b3107583af0b427bfb5a5659',x'01a22753b2c676aaa83997dd12911867');
INSERT INTO "task_relations" VALUES(x'01a22753b43a72288d475cdbd7423a33',x'01a22753b3a6763e9ca1ef9cf0bd60d0',x'01a22753b3107583af0b427bfb5a5659','blocks',NULL,1795956126778,'user','You');
INSERT INTO "comments" VALUES(x'01a22753b4d17753bc2ac2e073b9f8b9',x'01a22753b3107583af0b427bfb5a5659','The neighbours like the garden plan.',NULL,'user','You',NULL,'cli',1795956126929,NULL,NULL,NULL,1);
INSERT INTO "text_revisions" VALUES(x'01a22753b222775d802682ae0fa3f450','project',x'01a22753b222704e95b6a858ba46c46b','Things to do at home and in the garden.',NULL,'normal',NULL,'user','You',NULL,1795956126242,NULL);
INSERT INTO "text_revisions" VALUES(x'01a22753b3107efcbdaf782e5b39d5bc','task',x'01a22753b3107583af0b427bfb5a5659','Beds, paths and a pond.

- [ ] measure
- [x] sketch',NULL,'normal',NULL,'user','You',NULL,1795956126480,NULL);
INSERT INTO "text_revisions" VALUES(x'01a22753b3ef7e42a3da7218c98ead47','task',x'01a22753b3ef7540b0f0c61e4ecee4fd','Ship it **soon**.',NULL,'normal',NULL,'user','You',NULL,1795956126703,NULL);
INSERT INTO "text_revisions" VALUES(x'01a22753b48676278f521a9d63640bda','task',x'01a22753b3107583af0b427bfb5a5659','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a22753b3107efcbdaf782e5b39d5bc','normal',NULL,'user','You',NULL,1795956126854,NULL);
INSERT INTO "time_entries" VALUES(x'01a22753b51e7a24a30fd9e29baf4a96',x'01a22753b3107583af0b427bfb5a5659','2026-11-20',90,'First sketch',NULL,'user','You',NULL,1795956127006,NULL,NULL,NULL,1,NULL);
INSERT INTO "time_entries" VALUES(x'01a22753b9a57c2dbb18ec9c4310f5f6',x'01a22753b3107583af0b427bfb5a5659','2026-11-21',45,'',NULL,'user','You',NULL,1795956128165,NULL,NULL,NULL,1,x'01a22753b95573e09d993b0cec1b3709');
INSERT INTO "timer" VALUES(1,x'01a22753b35e75f09a7d3900918b76df',1795956127235,'user','You',1795956127235,0,'',NULL,NULL);
INSERT INTO "activity" VALUES(1,x'01a22753b2227517b4d46492795489ed',1795956126242,'project.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','project',x'01a22753b222704e95b6a858ba46c46b','{"fields":{"created":{"after":true},"key":{"after":"TM"},"name":{"after":"Home tasks"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(2,x'01a22753b27c7555881360248b4ec353',1795956126332,'project.create','user','You','cli',NULL,x'01a22753b27c76f38ae7cba8d188cc85','project',x'01a22753b27c76f38ae7cba8d188cc85','{"fields":{"created":{"after":true},"key":{"after":"ACM"},"name":{"after":"Acme website"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(3,x'01a22753b2c67da5803f835e93b9b3b7',1795956126406,'label.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','label',x'01a22753b2c676aaa83997dd12911867','{"fields":{"created":{"after":true},"name":{"after":"Urgent"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(4,x'01a22753b3107c35b076950ca6bdd36f',1795956126480,'task.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3107583af0b427bfb5a5659','{"fields":{"created":{"after":true},"key":{"after":"TM-1"},"status":{"after":"01a22753-b222-7d50-8bc3-e23497ebbbee"},"title":{"after":"Plan the garden"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(5,x'01a22753b35e78e9a0b84187ec6e0069',1795956126558,'task.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b35e75f09a7d3900918b76df','{"fields":{"created":{"after":true},"key":{"after":"TM-2"},"status":{"after":"01a22753-b222-7d50-8bc3-e23497ebbbee"},"title":{"after":"Buy seeds"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(6,x'01a22753b3a6769eac6ad834b7059261',1795956126630,'task.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3a6763e9ca1ef9cf0bd60d0','{"fields":{"created":{"after":true},"key":{"after":"TM-3"},"status":{"after":"01a22753-b222-7d50-8bc3-e23497ebbbee"},"title":{"after":"Fix the fence"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(7,x'01a22753b3ef7e0f96702f49b50019a5',1795956126703,'task.create','user','You','cli',NULL,x'01a22753b27c76f38ae7cba8d188cc85','task',x'01a22753b3ef7540b0f0c61e4ecee4fd','{"fields":{"created":{"after":true},"key":{"after":"ACM-1"},"status":{"after":"01a22753-b27c-70f8-8133-06e1dc8f8f1b"},"title":{"after":"Launch the homepage"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(8,x'01a22753b43a71268af47553aa8ae09e',1795956126778,'relation.add','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','relation',x'01a22753b43a72288d475cdbd7423a33','{"fields":{"link":{"after":{"from":"01a22753-b3a6-763e-9ca1-ef9cf0bd60d0","kind":"blocks","to":"01a22753-b310-7583-af0b-427bfb5a5659"}}}}','{"set":{"link":null}}',NULL);
INSERT INTO "activity" VALUES(9,x'01a22753b4867a04b6c64c76a0abe5fb',1795956126854,'task.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3107583af0b427bfb5a5659','{"fields":{"description":{"after":{"revision":"01a22753-b486-7627-8f52-1a9d63640bda"},"before":{"revision":"01a22753-b310-7efc-bdaf-782e5b39d5bc"}}}}','{"set":{"description":{"revision":"01a22753-b310-7efc-bdaf-782e5b39d5bc"}}}',NULL);
INSERT INTO "activity" VALUES(10,x'01a22753b4d17bcb9191e3199f6205bd',1795956126929,'comment.add','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','comment',x'01a22753b4d17753bc2ac2e073b9f8b9','{"fields":{"body":{"after":"The neighbours like the garden plan."},"created":{"after":true},"task":{"after":"TM-1"}}}','{"set":{"body":null,"created":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(11,x'01a22753b51e7d95aceb930a590350e3',1795956127006,'time.log','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','time_entry',x'01a22753b51e7a24a30fd9e29baf4a96','{"fields":{"created":{"after":true},"date":{"after":"2026-11-20"},"minutes":{"after":90},"note":{"after":"First sketch"},"task":{"after":"TM-1"}}}','{"set":{"created":null,"date":null,"minutes":null,"note":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(12,x'01a22753b56b7fd0a3300fa812e4a066',1795956127083,'reminder.set','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3107583af0b427bfb5a5659','{"fields":{"reminder":{"after":{"at":"2026-11-30T09:00:00.000Z"}}}}','{"set":{"reminder":null}}',NULL);
INSERT INTO "activity" VALUES(13,x'01a22753b5b777918e45734610ff3add',1795956127159,'task.move','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3a6763e9ca1ef9cf0bd60d0','{"fields":{"closed_at":{"after":1795956127159},"rank":{"after":"i","before":"i002"},"status":{"after":"01a22753-b222-7313-83f4-280938aaa740","before":"01a22753-b222-7d50-8bc3-e23497ebbbee"}}}','{"set":{"closed_at":null,"rank":"i002","status":"01a22753-b222-7d50-8bc3-e23497ebbbee"}}',NULL);
INSERT INTO "activity" VALUES(14,x'01a22753b603738ab7e5254b0fbc52d1',1795956127235,'timer.start','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','timer',x'01a22753b1b9704d91d423168d7d28e0','{"fields":{"timer":{"after":{"actor_kind":"user","actor_name":"You","elapsed_ms":0,"note":"","running_since":1795956127235,"started_at":1795956127235,"task":"01a22753-b35e-75f0-9a7d-3900918b76df"}}}}','{"set":{"timer":null}}',NULL);
INSERT INTO "activity" VALUES(15,x'01a22753b65272d5a4588176060b9e25',1795956127314,'wiki.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b6527cd995da5e471fd0f34b','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(16,x'01a22753b6a075018af0ac4e0ee0203d',1795956127392,'wiki.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b6a07cad90f505baca6f8450','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(17,x'01a22753b6ee780c86ff2feb21e68a48',1795956127470,'wiki.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b6a07cad90f505baca6f8450','{"fields":{"body":{"after":{"revision":"01a22753-b6ee-75d7-80ce-5a4a539a5589"},"before":{"revision":"01a22753-b6a0-7b4b-8c67-6d77e10b9ce6"}}}}','{"set":{"body":{"revision":"01a22753-b6a0-7b4b-8c67-6d77e10b9ce6"}}}',NULL);
INSERT INTO "activity" VALUES(18,x'01a22753b73b7df682ec1ae9148c2c3f',1795956127547,'wiki.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b6527cd995da5e471fd0f34b','{"fields":{"home":{"after":true,"before":false}}}','{"set":{"home":false}}',NULL);
INSERT INTO "activity" VALUES(19,x'01a22753b7887b90868133ed8562f5bd',1795956127624,'wiki.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b7887a1c8d232585b090e8bd','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(20,x'01a22753b7d4794181557ad5a885135f',1795956127700,'wiki.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','wiki_page',x'01a22753b7887a1c8d232585b090e8bd','{"fields":{"template":{"after":true,"before":false}}}','{"set":{"template":false}}',NULL);
INSERT INTO "activity" VALUES(21,x'01a22753b81e7c5b9e0e72f1242183f5',1795956127774,'version.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','version',x'01a22753b81e7e77a8aed928a1cc6900','{"fields":{"record":{"after":{"created_at":1795956127774,"description":"","due_date":"2027-03-01","name":"Spring","project":"01a22753-b222-704e-95b6-a858ba46c46b","rank":"i","sharing":"none","status":"open","updated_at":1795956127774}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(22,x'01a22753b86c71c1860666ce5d9532dd',1795956127852,'task.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3107583af0b427bfb5a5659','{"fields":{"fix_version":{"after":"01a22753-b81e-7e77-a8ae-d928a1cc6900"}}}','{"set":{"fix_version":null}}',NULL);
INSERT INTO "activity" VALUES(23,x'01a22753b8b67bcd9074b452b6786a31',1795956127926,'field.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','custom_field',x'01a22753b8b675779c4260a6f483da95','{"fields":{"created":{"after":true},"name":{"after":"Cost"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(24,x'01a22753b9057c22811313c0eeec950c',1795956128005,'task.update','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753b3107583af0b427bfb5a5659','{"fields":{"cf:01a22753-b8b6-7577-9c42-60a6f483da95":{"after":12.5}}}','{"set":{"cf:01a22753-b8b6-7577-9c42-60a6f483da95":null}}',NULL);
INSERT INTO "activity" VALUES(25,x'01a22753b9557fc2ace3f400753a9d7e',1795956128085,'work_kind.create','user','You','cli',NULL,NULL,'work_kind',x'01a22753b95573e09d993b0cec1b3709','{"fields":{"record":{"after":{"created_at":1795956128085,"created_by_kind":"user","created_by_name":"You","name":"Digging","updated_at":1795956128085}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(26,x'01a22753b9a57aa3b24d6748ee96e8af',1795956128165,'time.log','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','time_entry',x'01a22753b9a57c2dbb18ec9c4310f5f6','{"fields":{"created":{"after":true},"date":{"after":"2026-11-21"},"minutes":{"after":45},"task":{"after":"TM-1"},"work_kind":{"after":"01a22753-b955-73e0-9d99-3b0cec1b3709"}}}','{"set":{"created":null,"date":null,"minutes":null,"task":null,"work_kind":null}}',NULL);
INSERT INTO "activity" VALUES(27,x'01a22753b9f0770aab8b8df88d193b85',1795956128240,'type.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task_type',x'01a22753b9f07f65a6495fd5e71670c3','{"fields":{"created":{"after":true},"name":{"after":"Epic"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(28,x'01a22753ba3a73028478b02d4f1c8f0a',1795956128314,'task.create','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753ba3a70adb487677cb6386b0d','{"fields":{"created":{"after":true},"key":{"after":"TM-4"},"status":{"after":"01a22753-b222-7d50-8bc3-e23497ebbbee"},"title":{"after":"Water the plants"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(29,x'01a22753ba897fe08457678f207303f1',1795956128393,'recurrence.set','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','series',x'01a22753ba897971a803c7ede14f4d8b','{"fields":{"record":{"after":{"created_at":1795956128393,"created_by_kind":"user","created_by_name":"You","current":"01a22753-ba3a-70ad-b487-677cb6386b0d","made":1,"pattern":{"due_in_days":0,"title":"Water the plants","type":"Task"},"project":"01a22753-b222-704e-95b6-a858ba46c46b","rule":{"create":"on_close","every":"week","from":"schedule","interval":1,"starts":"2026-12-02","weekdays":["wed"]},"updated_at":1795956128393}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(30,x'01a22753ba897fe08457678f207303f1',1795956128393,'recurrence.set','user','You','cli',NULL,x'01a22753b222704e95b6a858ba46c46b','task',x'01a22753ba3a70adb487677cb6386b0d','{"fields":{"series":{"after":"01a22753-ba89-7971-a803-c7ede14f4d8b"}}}','{"set":{"series":null}}',NULL);
INSERT INTO "search_docs" VALUES(1,'task',x'01a22753b3107583af0b427bfb5a5659',x'01a22753b3107583af0b427bfb5a5659',x'01a22753b222704e95b6a858ba46c46b','Plan the garden','Beds, paths, a pond and a shed.
measure
sketch
',1795956126854);
INSERT INTO "search_docs" VALUES(2,'task',x'01a22753b35e75f09a7d3900918b76df',x'01a22753b35e75f09a7d3900918b76df',x'01a22753b222704e95b6a858ba46c46b','Buy seeds','',1795956126558);
INSERT INTO "search_docs" VALUES(3,'task',x'01a22753b3a6763e9ca1ef9cf0bd60d0',x'01a22753b3a6763e9ca1ef9cf0bd60d0',x'01a22753b222704e95b6a858ba46c46b','Fix the fence','',1795956126630);
INSERT INTO "search_docs" VALUES(4,'task',x'01a22753b3ef7540b0f0c61e4ecee4fd',x'01a22753b3ef7540b0f0c61e4ecee4fd',x'01a22753b27c76f38ae7cba8d188cc85','Launch the homepage','Ship it soon.
',1795956126703);
INSERT INTO "search_docs" VALUES(5,'comment',x'01a22753b4d17753bc2ac2e073b9f8b9',x'01a22753b3107583af0b427bfb5a5659',x'01a22753b222704e95b6a858ba46c46b','Plan the garden','The neighbours like the garden plan.
',1795956126929);
INSERT INTO "search_docs" VALUES(6,'wiki',x'01a22753b6527cd995da5e471fd0f34b',NULL,x'01a22753b222704e95b6a858ba46c46b','Garden notes','The plan is in TM-1. Seeds are on Seeds.
',1795956127314);
INSERT INTO "search_docs" VALUES(7,'wiki',x'01a22753b6a07cad90f505baca6f8450',NULL,x'01a22753b222704e95b6a858ba46c46b','Seeds','Tomatoes, beans and peas.
',1795956127470);
INSERT INTO "search_docs" VALUES(8,'wiki',x'01a22753b7887a1c8d232585b090e8bd',NULL,x'01a22753b222704e95b6a858ba46c46b','Meeting notes','Who
What
',1795956127624);
INSERT INTO "search_docs" VALUES(9,'task',x'01a22753ba3a70adb487677cb6386b0d',x'01a22753ba3a70adb487677cb6386b0d',x'01a22753b222704e95b6a858ba46c46b','Water the plants','',1795956128314);
INSERT INTO "wiki_pages" VALUES(x'01a22753b6527cd995da5e471fd0f34b',x'01a22753b222704e95b6a858ba46c46b',NULL,'i','Garden notes','garden notes','garden-notes',x'01a22753b652717e971cfebe33990491',0,1795956127314,1795956127547,NULL,NULL,1,0);
INSERT INTO "wiki_pages" VALUES(x'01a22753b6a07cad90f505baca6f8450',x'01a22753b222704e95b6a858ba46c46b',x'01a22753b6527cd995da5e471fd0f34b','i','Seeds','seeds','seeds',x'01a22753b6ee75d780ce5a4a539a5589',0,1795956127392,1795956127470,NULL,NULL,0,0);
INSERT INTO "wiki_pages" VALUES(x'01a22753b7887a1c8d232585b090e8bd',x'01a22753b222704e95b6a858ba46c46b',NULL,'i001','Meeting notes','meeting notes','meeting-notes',x'01a22753b7887b04ba08c721b00ec748',0,1795956127624,1795956127700,NULL,NULL,0,1);
INSERT INTO "wiki_revisions" VALUES(x'01a22753b652717e971cfebe33990491',x'01a22753b6527cd995da5e471fd0f34b','The plan is in TM-1. Seeds are on [[Seeds]].',NULL,'normal',NULL,'user','You',NULL,1795956127314,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a22753b6a07b4b8c676d77e10b9ce6',x'01a22753b6a07cad90f505baca6f8450','Tomatoes and beans.',NULL,'normal',NULL,'user','You',NULL,1795956127392,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a22753b6ee75d780ce5a4a539a5589',x'01a22753b6a07cad90f505baca6f8450','Tomatoes, beans and peas.',x'01a22753b6a07b4b8c676d77e10b9ce6','normal',NULL,'user','You',NULL,1795956127470,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a22753b7887b04ba08c721b00ec748',x'01a22753b7887a1c8d232585b090e8bd','## Who

## What',NULL,'normal',NULL,'user','You',NULL,1795956127624,NULL);
INSERT INTO "reminders" VALUES(x'01a22753b56b77168a96c384e0ec9522',x'01a22753b3107583af0b427bfb5a5659',1796029200000,NULL,NULL,'','user','You',1795956127083,NULL,NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a22753b6527cd995da5e471fd0f34b',0,'wiki','Seeds',NULL,'seeds','seeds','','',NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a22753b6527cd995da5e471fd0f34b',1,'task','TM-1',NULL,'','','','',1);
INSERT INTO "custom_fields" VALUES(x'01a22753b8b675779c4260a6f483da95',x'01a22753b222704e95b6a858ba46c46b','Cost','cost','cost','decimal','[]',NULL,'[]',0,'i',1795956127926);
INSERT INTO "custom_values" VALUES(x'01a22753b3107583af0b427bfb5a5659',x'01a22753b8b675779c4260a6f483da95',12.5);
INSERT INTO "versions" VALUES(x'01a22753b81e7e77a8aed928a1cc6900',x'01a22753b222704e95b6a858ba46c46b','Spring','spring','','open',NULL,'2027-03-01','none','i',1795956127774,1795956127774);
INSERT INTO "task_series" VALUES(x'01a22753ba897971a803c7ede14f4d8b',x'01a22753b222704e95b6a858ba46c46b','{"every":"week","interval":1,"weekdays":["wed"],"starts":"2026-12-02","from":"schedule","create":"on_close"}','{"title":"Water the plants","type":"Task","due_in_days":0}',x'01a22753ba3a70adb487677cb6386b0d',NULL,1,NULL,1795956128393,'user','You',1795956128393);
INSERT INTO "work_kinds" VALUES(x'01a22753b95573e09d993b0cec1b3709','Digging','digging',NULL,1795956128085,'user','You',1795956128085);
INSERT INTO "task_types" VALUES(x'01a22753b222739cbbcb2f5879f06ff0',x'01a22753b222704e95b6a858ba46c46b','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b2227394b6560b7f91ab68f1',x'01a22753b222704e95b6a858ba46c46b','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b22279ee9e1d3dc0debd7a29',x'01a22753b222704e95b6a858ba46c46b','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b2227da4a921333416692951',x'01a22753b222704e95b6a858ba46c46b','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b27c7ff78816656cee81bdf4',x'01a22753b27c76f38ae7cba8d188cc85','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b27c70238a81959cf54f3e82',x'01a22753b27c76f38ae7cba8d188cc85','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b27c72c6bfc08081bfc0ca56',x'01a22753b27c76f38ae7cba8d188cc85','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b27c781082bf1779a21aad90',x'01a22753b27c76f38ae7cba8d188cc85','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a22753b9f07f65a6495fd5e71670c3',x'01a22753b222704e95b6a858ba46c46b','Epic','epic','epic','grey','ssst',0,NULL);
CREATE INDEX projects_parent ON projects (parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX project_key_aliases_project ON project_key_aliases (project_id);
CREATE INDEX tasks_board   ON tasks (project_id, status_id, rank) WHERE deleted_at IS NULL;
CREATE INDEX tasks_due     ON tasks (due_date) WHERE deleted_at IS NULL AND due_date IS NOT NULL;
CREATE INDEX tasks_parent  ON tasks (parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX tasks_updated ON tasks (project_id, updated_at);
CREATE INDEX tasks_trash   ON tasks (deleted_group) WHERE deleted_at IS NOT NULL;
CREATE INDEX task_key_aliases_task ON task_key_aliases (task_id);
CREATE INDEX task_labels_label ON task_labels (label_id);
CREATE INDEX task_relations_to ON task_relations (to_task, kind);
CREATE INDEX comments_task  ON comments (task_id, created_at);
CREATE INDEX comments_trash ON comments (deleted_group) WHERE deleted_at IS NOT NULL;
CREATE INDEX comment_revisions_comment ON comment_revisions (comment_id, created_at);
CREATE INDEX text_revisions_owner ON text_revisions (owner_kind, owner_id, created_at);
CREATE INDEX time_entries_task  ON time_entries (task_id, work_date);
CREATE INDEX time_entries_date  ON time_entries (work_date) WHERE deleted_at IS NULL;
CREATE INDEX time_entries_trash ON time_entries (deleted_group) WHERE deleted_at IS NOT NULL;
CREATE INDEX attachments_owner ON attachments (owner_kind, owner_id);
CREATE INDEX attachments_blob  ON attachments (sha256);
CREATE INDEX attachments_trash ON attachments (deleted_group) WHERE deleted_at IS NOT NULL;
CREATE INDEX saved_views_project ON saved_views (project_id);
CREATE INDEX activity_entity  ON activity (entity_kind, entity_id, seq);
CREATE INDEX activity_project ON activity (project_id, seq);
CREATE INDEX activity_session ON activity (session_id, seq) WHERE session_id IS NOT NULL;
CREATE INDEX activity_group   ON activity (group_id);
CREATE TRIGGER search_docs_insert AFTER INSERT ON search_docs BEGIN
  INSERT INTO fts_words (rowid, title, body) VALUES (new.docid, new.title, new.body);
  INSERT INTO fts_grams (rowid, title, body) VALUES (new.docid, new.title, new.body);
END;
CREATE TRIGGER search_docs_delete AFTER DELETE ON search_docs BEGIN
  INSERT INTO fts_words (fts_words, rowid, title, body) VALUES ('delete', old.docid, old.title, old.body);
  INSERT INTO fts_grams (fts_grams, rowid, title, body) VALUES ('delete', old.docid, old.title, old.body);
END;
CREATE TRIGGER search_docs_update AFTER UPDATE OF title, body ON search_docs BEGIN
  INSERT INTO fts_words (fts_words, rowid, title, body) VALUES ('delete', old.docid, old.title, old.body);
  INSERT INTO fts_grams (fts_grams, rowid, title, body) VALUES ('delete', old.docid, old.title, old.body);
  INSERT INTO fts_words (rowid, title, body) VALUES (new.docid, new.title, new.body);
  INSERT INTO fts_grams (rowid, title, body) VALUES (new.docid, new.title, new.body);
END;
CREATE INDEX wiki_pages_parent ON wiki_pages (project_id, parent_id, rank);
CREATE UNIQUE INDEX wiki_pages_one_brief ON wiki_pages (project_id) WHERE is_agent_brief = 1;
CREATE INDEX wiki_revisions_page ON wiki_revisions (page_id, created_at);
CREATE INDEX request_log_at ON request_log (at);
CREATE UNIQUE INDEX wiki_pages_name ON wiki_pages (project_id, title_fold)
  WHERE deleted_at IS NULL;
CREATE INDEX tasks_subtasks ON tasks (parent_id, subtask_rank)
  WHERE parent_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX reminders_at ON reminders (remind_at) WHERE remind_at IS NOT NULL;
CREATE INDEX drafts_owner ON drafts (owner_kind, owner_id);
CREATE INDEX drafts_updated ON drafts (updated_at);
CREATE INDEX text_links_name_fold ON text_links (name_fold) WHERE target_kind = 'wiki';
CREATE INDEX text_links_name_slug ON text_links (name_slug) WHERE target_kind = 'wiki';
CREATE INDEX text_links_tail_fold ON text_links (tail_fold) WHERE tail_fold <> '';
CREATE INDEX text_links_tail_slug ON text_links (tail_slug) WHERE tail_slug <> '';
CREATE INDEX text_links_task      ON text_links (task_number) WHERE target_kind = 'task';
CREATE UNIQUE INDEX wiki_pages_one_home ON wiki_pages (project_id) WHERE is_home = 1;
CREATE UNIQUE INDEX custom_fields_name ON custom_fields (ifnull(project_id, x''), name_fold);
CREATE INDEX custom_fields_project ON custom_fields (project_id);
CREATE INDEX custom_fields_query_name ON custom_fields (query_name);
CREATE INDEX custom_values_field ON custom_values (field_id, value);
CREATE INDEX tasks_fix_version ON tasks (fix_version_id) WHERE fix_version_id IS NOT NULL;
CREATE INDEX task_series_project ON task_series (project_id);
CREATE INDEX task_series_due ON task_series (next_date)
    WHERE ended_at IS NULL AND next_date IS NOT NULL;
CREATE INDEX tasks_series ON tasks (series_id) WHERE series_id IS NOT NULL;
CREATE UNIQUE INDEX templates_name ON templates (kind, coalesce(project_id, x''), name_fold);
CREATE INDEX time_entries_work_kind ON time_entries (work_kind_id)
    WHERE work_kind_id IS NOT NULL;
CREATE UNIQUE INDEX task_types_one_default ON task_types (project_id) WHERE is_default = 1;
CREATE UNIQUE INDEX sprints_one_active ON sprints (project_id) WHERE state = 'active';
CREATE INDEX tasks_sprint ON tasks (sprint_id) WHERE sprint_id IS NOT NULL;
CREATE UNIQUE INDEX automation_rules_name
    ON automation_rules (coalesce(project_id, x''), name_fold);
CREATE INDEX automation_rules_trigger ON automation_rules (trigger_kind) WHERE enabled = 1;
CREATE INDEX automation_runs_rule ON automation_runs (rule_id, at);
CREATE INDEX automation_runs_at ON automation_runs (at);
CREATE INDEX automation_notices_open ON automation_notices (at) WHERE acked_at IS NULL;
CREATE UNIQUE INDEX dashboards_name ON dashboards (coalesce(project_id, x''), name_fold);
CREATE INDEX projects_folder ON projects (folder_id) WHERE folder_id IS NOT NULL;
CREATE INDEX activity_at ON activity (at);
CREATE INDEX proposals_waiting ON proposals (created_at) WHERE status = 'pending';
CREATE INDEX proposals_session ON proposals (session_id, created_at);
CREATE INDEX proposals_agent ON proposals (agent_name, created_at);
CREATE TRIGGER file_texts_with_blob AFTER DELETE ON blobs BEGIN
  DELETE FROM file_texts WHERE sha256 = old.sha256;
END;
CREATE INDEX search_docs_task ON search_docs (task_id, kind) WHERE task_id IS NOT NULL;
CREATE INDEX baselines_newest ON baselines (project_id, created_at);
CREATE INDEX baseline_tasks_task ON baseline_tasks (task_id);
CREATE INDEX calendar_feeds_owner ON calendar_feeds (actor_kind, actor_name);
CREATE INDEX wiki_mirror_files_page ON wiki_mirror_files (page_id) WHERE page_id IS NOT NULL;
CREATE INDEX repositories_project ON repositories (project_id, created_at);
CREATE INDEX commits_hash ON commits (hash);
CREATE INDEX commit_branches_branch ON commit_branches (repository_id, branch);
CREATE INDEX commit_tasks_task ON commit_tasks (task_id) WHERE task_id IS NOT NULL;
CREATE INDEX attachment_versions_blob  ON attachment_versions (sha256);
CREATE INDEX attachment_versions_trash ON attachment_versions (deleted_group)
  WHERE deleted_at IS NOT NULL;
CREATE TRIGGER attachments_first_version AFTER INSERT ON attachments
  WHEN new.version_id IS NULL
BEGIN
  INSERT INTO attachment_versions (id, attachment_id, number, mime, size, sha256, width, height,
                                   actor_kind, actor_name, created_at)
  VALUES (unhex(substr(hex(new.id), 1, 12) || hex(randomblob(10))), new.id, 1, new.mime, new.size, new.sha256,
          new.width, new.height, new.actor_kind, new.actor_name, new.created_at);
  UPDATE attachments SET version_id = (SELECT v.id FROM attachment_versions v
                                        WHERE v.attachment_id = new.id AND v.number = 1)
   WHERE id = new.id;
END;
CREATE UNIQUE INDEX holidays_day ON holidays (ifnull(project_id, x''), day);
INSERT INTO "fts_words"("fts_words") VALUES('rebuild');
INSERT INTO "fts_grams"("fts_grams") VALUES('rebuild');
PRAGMA user_version = 31;
COMMIT;
