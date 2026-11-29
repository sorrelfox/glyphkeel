-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- A Glyphkeel workspace written by glyphkeel 0.1.14.
-- release: 0.1.14
-- schema: 29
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
    CHECK (agent_rules IS NULL OR (json_valid(agent_rules) AND json_type(agent_rules) = 'object')), folder_id BLOB REFERENCES project_folders (id)) STRICT;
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
    CHECK (series_id IS NULL OR length(series_id) = 16), cover_id BLOB CHECK (cover_id IS NULL OR length(cover_id) = 16), sprint_id BLOB CHECK (sprint_id IS NULL OR length(sprint_id) = 16),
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
) STRICT;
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
INSERT INTO "meta" VALUES('workspace_id','01a22687-8972-708e-a44d-a515e50c1bff');
INSERT INTO "meta" VALUES('created_at','1795942746482');
INSERT INTO "meta" VALUES('created_by_version','0.1.14');
INSERT INTO "projects" VALUES(x'01a2268789de7ace9bf381e511c96bef',NULL,'i','TM','Home tasks','home tasks','Things to do at home and in the garden.',x'01a2268789de7c8baef1425c4f8fce30','green','rocket','active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',5,1795942746590,1795942748723,NULL,NULL,NULL,NULL);
INSERT INTO "projects" VALUES(x'01a226878a3978f79cb6583f5006ec74',NULL,'i001','ACM','Acme website','acme website','',NULL,'blue',NULL,'active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',2,1795942746681,1795942747075,NULL,NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a2268789de708f9039e7acd4cf0f54',x'01a2268789de7ace9bf381e511c96bef','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a2268789de762d8a05f3386a889c16',x'01a2268789de7ace9bf381e511c96bef','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a2268789de7d258ebe85f9fba574c9',x'01a2268789de7ace9bf381e511c96bef','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a2268789de7b47b698bd80cda9b5db',x'01a2268789de7ace9bf381e511c96bef','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a2268789de7c4b866d54e7b6da2202',x'01a2268789de7ace9bf381e511c96bef','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a226878a397028a853cf06d450139b',x'01a226878a3978f79cb6583f5006ec74','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a226878a397d389cf060c805d291b3',x'01a226878a3978f79cb6583f5006ec74','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a226878a39777c955a91f94456b3af',x'01a226878a3978f79cb6583f5006ec74','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a226878a397107b263433812bc0be1',x'01a226878a3978f79cb6583f5006ec74','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a226878a397e2e866a0d9ef947e6f1',x'01a226878a3978f79cb6583f5006ec74','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "labels" VALUES(x'01a226878a887a80b725839de4e18b3b',x'01a2268789de7ace9bf381e511c96bef','Urgent','urgent','red','i');
INSERT INTO "tasks" VALUES(x'01a226878ada703db749c6089051796f',x'01a2268789de7ace9bf381e511c96bef',1,'Plan the garden','plan the garden','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a226878c5c734bab4bd7ab1dedd2b1',x'01a2268789de708f9039e7acd4cf0f54',1795942746842,x'01a2268789de74009a2cf951a96764a5',3,NULL,'i',NULL,'2026-12-01',120,NULL,1,2,135,NULL,NULL,NULL,1795942746842,'user','You',1795942748409,1795942748573,NULL,NULL,NULL,4,NULL,x'01a22687900f7bff9939dab6a6311ac8',NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a226878b27715c836f26d21d2d92f1',x'01a2268789de7ace9bf381e511c96bef',2,'Buy seeds','buy seeds','',NULL,x'01a2268789de708f9039e7acd4cf0f54',1795942746919,x'01a2268789de74009a2cf951a96764a5',0,x'01a226878ada703db749c6089051796f','i001',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795942746919,'user','You',1795942746919,1795942746919,NULL,NULL,NULL,1,'i',NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a226878b717987beb04a6ddbe3772b',x'01a2268789de7ace9bf381e511c96bef',3,'Fix the fence','fix the fence','',NULL,x'01a2268789de7c4b866d54e7b6da2202',1795942747559,x'01a2268789de74009a2cf951a96764a5',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795942746993,'user','You',1795942747559,1795942747559,1795942747559,NULL,NULL,4,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a226878bc37fa68a5324b9b7688899',x'01a226878a3978f79cb6583f5006ec74',1,'Launch the homepage','launch the homepage','Ship it **soon**.',x'01a226878bc376468a4e51bdffdee9a0',x'01a226878a397028a853cf06d450139b',1795942747075,x'01a226878a3972ea9eec1c598a24fc63',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795942747075,'user','You',1795942747075,1795942747075,NULL,NULL,NULL,1,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a2268792337e5cb89beca8e176e2bc',x'01a2268789de7ace9bf381e511c96bef',4,'Water the plants','water the plants','',NULL,x'01a2268789de708f9039e7acd4cf0f54',1795942748723,x'01a2268789de74009a2cf951a96764a5',0,NULL,'i002',NULL,'2026-12-02',NULL,NULL,0,0,0,NULL,NULL,NULL,1795942748723,'user','You',1795942748803,1795942748803,NULL,NULL,NULL,2,NULL,NULL,x'01a2268792837650834be4fa4480bbe1',NULL,NULL);
INSERT INTO "task_labels" VALUES(x'01a226878ada703db749c6089051796f',x'01a226878a887a80b725839de4e18b3b');
INSERT INTO "task_relations" VALUES(x'01a226878c0e7b908605270b112a33f4',x'01a226878b717987beb04a6ddbe3772b',x'01a226878ada703db749c6089051796f','blocks',NULL,1795942747150,'user','You');
INSERT INTO "comments" VALUES(x'01a226878cb27c17b384b7a6b3ff9056',x'01a226878ada703db749c6089051796f','The neighbours like the garden plan.',NULL,'user','You',NULL,'cli',1795942747314,NULL,NULL,NULL,1);
INSERT INTO "text_revisions" VALUES(x'01a2268789de7c8baef1425c4f8fce30','project',x'01a2268789de7ace9bf381e511c96bef','Things to do at home and in the garden.',NULL,'normal',NULL,'user','You',NULL,1795942746590,NULL);
INSERT INTO "text_revisions" VALUES(x'01a226878ada78e3aac44ad835011283','task',x'01a226878ada703db749c6089051796f','Beds, paths and a pond.

- [ ] measure
- [x] sketch',NULL,'normal',NULL,'user','You',NULL,1795942746842,NULL);
INSERT INTO "text_revisions" VALUES(x'01a226878bc376468a4e51bdffdee9a0','task',x'01a226878bc37fa68a5324b9b7688899','Ship it **soon**.',NULL,'normal',NULL,'user','You',NULL,1795942747075,NULL);
INSERT INTO "text_revisions" VALUES(x'01a226878c5c734bab4bd7ab1dedd2b1','task',x'01a226878ada703db749c6089051796f','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a226878ada78e3aac44ad835011283','normal',NULL,'user','You',NULL,1795942747228,NULL);
INSERT INTO "time_entries" VALUES(x'01a226878d0370d3a1c0c7947c07f65d',x'01a226878ada703db749c6089051796f','2026-11-20',90,'First sketch',NULL,'user','You',NULL,1795942747395,NULL,NULL,NULL,1,NULL);
INSERT INTO "time_entries" VALUES(x'01a22687919d7b8b9f17363ba4f720c9',x'01a226878ada703db749c6089051796f','2026-11-21',45,'',NULL,'user','You',NULL,1795942748573,NULL,NULL,NULL,1,x'01a2268791467ee384d0b92339bf834a');
INSERT INTO "timer" VALUES(1,x'01a226878b27715c836f26d21d2d92f1',1795942747635,'user','You',1795942747635,0,'',NULL,NULL);
INSERT INTO "activity" VALUES(1,x'01a2268789de77a68d60bb5367f1544d',1795942746590,'project.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','project',x'01a2268789de7ace9bf381e511c96bef','{"fields":{"created":{"after":true},"key":{"after":"TM"},"name":{"after":"Home tasks"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(2,x'01a226878a397054809e3cf4df0a5d52',1795942746681,'project.create','user','You','cli',NULL,x'01a226878a3978f79cb6583f5006ec74','project',x'01a226878a3978f79cb6583f5006ec74','{"fields":{"created":{"after":true},"key":{"after":"ACM"},"name":{"after":"Acme website"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(3,x'01a226878a887281adbb017e733cf55d',1795942746760,'label.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','label',x'01a226878a887a80b725839de4e18b3b','{"fields":{"created":{"after":true},"name":{"after":"Urgent"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(4,x'01a226878ada7972b61b1227444ef866',1795942746842,'task.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878ada703db749c6089051796f','{"fields":{"created":{"after":true},"key":{"after":"TM-1"},"status":{"after":"01a22687-89de-708f-9039-e7acd4cf0f54"},"title":{"after":"Plan the garden"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(5,x'01a226878b277afc9b365a3ce9df2a98',1795942746919,'task.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878b27715c836f26d21d2d92f1','{"fields":{"created":{"after":true},"key":{"after":"TM-2"},"status":{"after":"01a22687-89de-708f-9039-e7acd4cf0f54"},"title":{"after":"Buy seeds"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(6,x'01a226878b717dd1b1722266c9b90c31',1795942746993,'task.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878b717987beb04a6ddbe3772b','{"fields":{"created":{"after":true},"key":{"after":"TM-3"},"status":{"after":"01a22687-89de-708f-9039-e7acd4cf0f54"},"title":{"after":"Fix the fence"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(7,x'01a226878bc3748bad9bced566bb7c44',1795942747075,'task.create','user','You','cli',NULL,x'01a226878a3978f79cb6583f5006ec74','task',x'01a226878bc37fa68a5324b9b7688899','{"fields":{"created":{"after":true},"key":{"after":"ACM-1"},"status":{"after":"01a22687-8a39-7028-a853-cf06d450139b"},"title":{"after":"Launch the homepage"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(8,x'01a226878c0e718586d05c4f4004d51b',1795942747150,'relation.add','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','relation',x'01a226878c0e7b908605270b112a33f4','{"fields":{"link":{"after":{"from":"01a22687-8b71-7987-beb0-4a6ddbe3772b","kind":"blocks","to":"01a22687-8ada-703d-b749-c6089051796f"}}}}','{"set":{"link":null}}',NULL);
INSERT INTO "activity" VALUES(9,x'01a226878c5c7968bd5fd26c66cada37',1795942747228,'task.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878ada703db749c6089051796f','{"fields":{"description":{"after":{"revision":"01a22687-8c5c-734b-ab4b-d7ab1dedd2b1"},"before":{"revision":"01a22687-8ada-78e3-aac4-4ad835011283"}}}}','{"set":{"description":{"revision":"01a22687-8ada-78e3-aac4-4ad835011283"}}}',NULL);
INSERT INTO "activity" VALUES(10,x'01a226878cb27bd3b13585b6118b2ce4',1795942747314,'comment.add','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','comment',x'01a226878cb27c17b384b7a6b3ff9056','{"fields":{"body":{"after":"The neighbours like the garden plan."},"created":{"after":true},"task":{"after":"TM-1"}}}','{"set":{"body":null,"created":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(11,x'01a226878d0375f481f065989f79c159',1795942747395,'time.log','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','time_entry',x'01a226878d0370d3a1c0c7947c07f65d','{"fields":{"created":{"after":true},"date":{"after":"2026-11-20"},"minutes":{"after":90},"note":{"after":"First sketch"},"task":{"after":"TM-1"}}}','{"set":{"created":null,"date":null,"minutes":null,"note":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(12,x'01a226878d5279029f6ddfe4bee9272d',1795942747474,'reminder.set','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878ada703db749c6089051796f','{"fields":{"reminder":{"after":{"at":"2026-11-30T09:00:00.000Z"}}}}','{"set":{"reminder":null}}',NULL);
INSERT INTO "activity" VALUES(13,x'01a226878da7735ab7c7a8a25ddfc74f',1795942747559,'task.move','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878b717987beb04a6ddbe3772b','{"fields":{"closed_at":{"after":1795942747559},"rank":{"after":"i","before":"i002"},"status":{"after":"01a22687-89de-7c4b-866d-54e7b6da2202","before":"01a22687-89de-708f-9039-e7acd4cf0f54"}}}','{"set":{"closed_at":null,"rank":"i002","status":"01a22687-89de-708f-9039-e7acd4cf0f54"}}',NULL);
INSERT INTO "activity" VALUES(14,x'01a226878df37c4cb53046199c88f789',1795942747635,'timer.start','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','timer',x'01a226878972708ea44da515e50c1bff','{"fields":{"timer":{"after":{"actor_kind":"user","actor_name":"You","elapsed_ms":0,"note":"","running_since":1795942747635,"started_at":1795942747635,"task":"01a22687-8b27-715c-836f-26d21d2d92f1"}}}}','{"set":{"timer":null}}',NULL);
INSERT INTO "activity" VALUES(15,x'01a226878e3f7852ad526d1871055705',1795942747711,'wiki.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878e3f7e78a8e52d3614b590f6','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(16,x'01a226878e8f7267b981ed48695a4271',1795942747791,'wiki.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878e8f7642b800ad78cafba15a','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(17,x'01a226878edd7179849fb4e220785382',1795942747869,'wiki.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878e8f7642b800ad78cafba15a','{"fields":{"body":{"after":{"revision":"01a22687-8edd-783a-9e9c-6886e838e442"},"before":{"revision":"01a22687-8e8f-7659-8936-1617e6b4d43b"}}}}','{"set":{"body":{"revision":"01a22687-8e8f-7659-8936-1617e6b4d43b"}}}',NULL);
INSERT INTO "activity" VALUES(18,x'01a226878f2879d181fd5f97a0429eb1',1795942747944,'wiki.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878e3f7e78a8e52d3614b590f6','{"fields":{"home":{"after":true,"before":false}}}','{"set":{"home":false}}',NULL);
INSERT INTO "activity" VALUES(19,x'01a226878f747c5bb1520ae780dd4ec3',1795942748020,'wiki.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878f7477bba02669518eb88658','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(20,x'01a226878fc371dd90bd975fd1b14d7f',1795942748099,'wiki.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','wiki_page',x'01a226878f7477bba02669518eb88658','{"fields":{"template":{"after":true,"before":false}}}','{"set":{"template":false}}',NULL);
INSERT INTO "activity" VALUES(21,x'01a22687900f7f888df0f04d417d492a',1795942748175,'version.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','version',x'01a22687900f7bff9939dab6a6311ac8','{"fields":{"record":{"after":{"created_at":1795942748175,"description":"","due_date":"2027-03-01","name":"Spring","project":"01a22687-89de-7ace-9bf3-81e511c96bef","rank":"i","sharing":"none","status":"open","updated_at":1795942748175}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(22,x'01a22687905f71039b28d7dce6cf0661',1795942748255,'task.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878ada703db749c6089051796f','{"fields":{"fix_version":{"after":"01a22687-900f-7bff-9939-dab6a6311ac8"}}}','{"set":{"fix_version":null}}',NULL);
INSERT INTO "activity" VALUES(23,x'01a2268790aa77168d686dac4d73f1b7',1795942748330,'field.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','custom_field',x'01a2268790aa7144990f1f1314ddb4c1','{"fields":{"created":{"after":true},"name":{"after":"Cost"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(24,x'01a2268790f9700ab8153fa7066f18ef',1795942748409,'task.update','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a226878ada703db749c6089051796f','{"fields":{"cf:01a22687-90aa-7144-990f-1f1314ddb4c1":{"after":12.5}}}','{"set":{"cf:01a22687-90aa-7144-990f-1f1314ddb4c1":null}}',NULL);
INSERT INTO "activity" VALUES(25,x'01a226879146764293f68b0ee93f20c1',1795942748486,'work_kind.create','user','You','cli',NULL,NULL,'work_kind',x'01a2268791467ee384d0b92339bf834a','{"fields":{"record":{"after":{"created_at":1795942748486,"created_by_kind":"user","created_by_name":"You","name":"Digging","updated_at":1795942748486}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(26,x'01a22687919d75658cd12f425313be8f',1795942748573,'time.log','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','time_entry',x'01a22687919d7b8b9f17363ba4f720c9','{"fields":{"created":{"after":true},"date":{"after":"2026-11-21"},"minutes":{"after":45},"task":{"after":"TM-1"},"work_kind":{"after":"01a22687-9146-7ee3-84d0-b92339bf834a"}}}','{"set":{"created":null,"date":null,"minutes":null,"task":null,"work_kind":null}}',NULL);
INSERT INTO "activity" VALUES(27,x'01a2268791e779f49046bd561519fa31',1795942748647,'type.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task_type',x'01a2268791e777d7a11226cf8872b11e','{"fields":{"created":{"after":true},"name":{"after":"Epic"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(28,x'01a2268792337dd6a129757ecd329235',1795942748723,'task.create','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a2268792337e5cb89beca8e176e2bc','{"fields":{"created":{"after":true},"key":{"after":"TM-4"},"status":{"after":"01a22687-89de-708f-9039-e7acd4cf0f54"},"title":{"after":"Water the plants"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(29,x'01a22687928370f4a5fd1d1d5a85d03a',1795942748803,'recurrence.set','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','series',x'01a2268792837650834be4fa4480bbe1','{"fields":{"record":{"after":{"created_at":1795942748803,"created_by_kind":"user","created_by_name":"You","current":"01a22687-9233-7e5c-b89b-eca8e176e2bc","made":1,"pattern":{"due_in_days":0,"title":"Water the plants","type":"Task"},"project":"01a22687-89de-7ace-9bf3-81e511c96bef","rule":{"create":"on_close","every":"week","from":"schedule","interval":1,"starts":"2026-12-02","weekdays":["wed"]},"updated_at":1795942748803}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(30,x'01a22687928370f4a5fd1d1d5a85d03a',1795942748803,'recurrence.set','user','You','cli',NULL,x'01a2268789de7ace9bf381e511c96bef','task',x'01a2268792337e5cb89beca8e176e2bc','{"fields":{"series":{"after":"01a22687-9283-7650-834b-e4fa4480bbe1"}}}','{"set":{"series":null}}',NULL);
INSERT INTO "search_docs" VALUES(1,'task',x'01a226878ada703db749c6089051796f',x'01a226878ada703db749c6089051796f',x'01a2268789de7ace9bf381e511c96bef','Plan the garden','Beds, paths, a pond and a shed.
measure
sketch
',1795942747228);
INSERT INTO "search_docs" VALUES(2,'task',x'01a226878b27715c836f26d21d2d92f1',x'01a226878b27715c836f26d21d2d92f1',x'01a2268789de7ace9bf381e511c96bef','Buy seeds','',1795942746919);
INSERT INTO "search_docs" VALUES(3,'task',x'01a226878b717987beb04a6ddbe3772b',x'01a226878b717987beb04a6ddbe3772b',x'01a2268789de7ace9bf381e511c96bef','Fix the fence','',1795942746993);
INSERT INTO "search_docs" VALUES(4,'task',x'01a226878bc37fa68a5324b9b7688899',x'01a226878bc37fa68a5324b9b7688899',x'01a226878a3978f79cb6583f5006ec74','Launch the homepage','Ship it soon.
',1795942747075);
INSERT INTO "search_docs" VALUES(5,'comment',x'01a226878cb27c17b384b7a6b3ff9056',x'01a226878ada703db749c6089051796f',x'01a2268789de7ace9bf381e511c96bef','Plan the garden','The neighbours like the garden plan.
',1795942747314);
INSERT INTO "search_docs" VALUES(6,'wiki',x'01a226878e3f7e78a8e52d3614b590f6',NULL,x'01a2268789de7ace9bf381e511c96bef','Garden notes','The plan is in TM-1. Seeds are on Seeds.
',1795942747711);
INSERT INTO "search_docs" VALUES(7,'wiki',x'01a226878e8f7642b800ad78cafba15a',NULL,x'01a2268789de7ace9bf381e511c96bef','Seeds','Tomatoes, beans and peas.
',1795942747869);
INSERT INTO "search_docs" VALUES(8,'wiki',x'01a226878f7477bba02669518eb88658',NULL,x'01a2268789de7ace9bf381e511c96bef','Meeting notes','Who
What
',1795942748020);
INSERT INTO "search_docs" VALUES(9,'task',x'01a2268792337e5cb89beca8e176e2bc',x'01a2268792337e5cb89beca8e176e2bc',x'01a2268789de7ace9bf381e511c96bef','Water the plants','',1795942748723);
INSERT INTO "wiki_pages" VALUES(x'01a226878e3f7e78a8e52d3614b590f6',x'01a2268789de7ace9bf381e511c96bef',NULL,'i','Garden notes','garden notes','garden-notes',x'01a226878e3f75c0b1e23c045a75c4f9',0,1795942747711,1795942747944,NULL,NULL,1,0);
INSERT INTO "wiki_pages" VALUES(x'01a226878e8f7642b800ad78cafba15a',x'01a2268789de7ace9bf381e511c96bef',x'01a226878e3f7e78a8e52d3614b590f6','i','Seeds','seeds','seeds',x'01a226878edd783a9e9c6886e838e442',0,1795942747791,1795942747869,NULL,NULL,0,0);
INSERT INTO "wiki_pages" VALUES(x'01a226878f7477bba02669518eb88658',x'01a2268789de7ace9bf381e511c96bef',NULL,'i001','Meeting notes','meeting notes','meeting-notes',x'01a226878f74713bb7b161b600a34af0',0,1795942748020,1795942748099,NULL,NULL,0,1);
INSERT INTO "wiki_revisions" VALUES(x'01a226878e3f75c0b1e23c045a75c4f9',x'01a226878e3f7e78a8e52d3614b590f6','The plan is in TM-1. Seeds are on [[Seeds]].',NULL,'normal',NULL,'user','You',NULL,1795942747711,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a226878e8f765989361617e6b4d43b',x'01a226878e8f7642b800ad78cafba15a','Tomatoes and beans.',NULL,'normal',NULL,'user','You',NULL,1795942747791,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a226878edd783a9e9c6886e838e442',x'01a226878e8f7642b800ad78cafba15a','Tomatoes, beans and peas.',x'01a226878e8f765989361617e6b4d43b','normal',NULL,'user','You',NULL,1795942747869,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a226878f74713bb7b161b600a34af0',x'01a226878f7477bba02669518eb88658','## Who

## What',NULL,'normal',NULL,'user','You',NULL,1795942748020,NULL);
INSERT INTO "reminders" VALUES(x'01a226878d52761aba327489b0fba630',x'01a226878ada703db749c6089051796f',1796029200000,NULL,NULL,'','user','You',1795942747474,NULL,NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a226878e3f7e78a8e52d3614b590f6',0,'wiki','Seeds',NULL,'seeds','seeds','','',NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a226878e3f7e78a8e52d3614b590f6',1,'task','TM-1',NULL,'','','','',1);
INSERT INTO "custom_fields" VALUES(x'01a2268790aa7144990f1f1314ddb4c1',x'01a2268789de7ace9bf381e511c96bef','Cost','cost','cost','decimal','[]',NULL,'[]',0,'i',1795942748330);
INSERT INTO "custom_values" VALUES(x'01a226878ada703db749c6089051796f',x'01a2268790aa7144990f1f1314ddb4c1',12.5);
INSERT INTO "versions" VALUES(x'01a22687900f7bff9939dab6a6311ac8',x'01a2268789de7ace9bf381e511c96bef','Spring','spring','','open',NULL,'2027-03-01','none','i',1795942748175,1795942748175);
INSERT INTO "task_series" VALUES(x'01a2268792837650834be4fa4480bbe1',x'01a2268789de7ace9bf381e511c96bef','{"every":"week","interval":1,"weekdays":["wed"],"starts":"2026-12-02","from":"schedule","create":"on_close"}','{"title":"Water the plants","type":"Task","due_in_days":0}',x'01a2268792337e5cb89beca8e176e2bc',NULL,1,NULL,1795942748803,'user','You',1795942748803);
INSERT INTO "work_kinds" VALUES(x'01a2268791467ee384d0b92339bf834a','Digging','digging',NULL,1795942748486,'user','You',1795942748486);
INSERT INTO "task_types" VALUES(x'01a2268789de74009a2cf951a96764a5',x'01a2268789de7ace9bf381e511c96bef','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a2268789de7dda833b727079fef149',x'01a2268789de7ace9bf381e511c96bef','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a2268789de764b97448e0c1f9bd6fd',x'01a2268789de7ace9bf381e511c96bef','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a2268789de71d889b4ca72c8d6303a',x'01a2268789de7ace9bf381e511c96bef','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a226878a3972ea9eec1c598a24fc63',x'01a226878a3978f79cb6583f5006ec74','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a226878a39745d91a2b785e457da35',x'01a226878a3978f79cb6583f5006ec74','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a226878a3976688cc5afe8e977111b',x'01a226878a3978f79cb6583f5006ec74','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a226878a3971038a620dd837b668c1',x'01a226878a3978f79cb6583f5006ec74','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a2268791e777d7a11226cf8872b11e',x'01a2268789de7ace9bf381e511c96bef','Epic','epic','epic','grey','ssst',0,NULL);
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
INSERT INTO "fts_words"("fts_words") VALUES('rebuild');
INSERT INTO "fts_grams"("fts_grams") VALUES('rebuild');
PRAGMA user_version = 29;
COMMIT;
