-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- A Glyphkeel workspace written by glyphkeel 0.1.13.
-- release: 0.1.13
-- schema: 26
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
                    'schedule')),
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
INSERT INTO "meta" VALUES('workspace_id','01a223b1-5d72-7976-8ab6-ba1d17497bb6');
INSERT INTO "meta" VALUES('created_at','1795895156082');
INSERT INTO "meta" VALUES('created_by_version','0.1.13');
INSERT INTO "projects" VALUES(x'01a223b15dcb7e0bb7758ab3ede25fa6',NULL,'i','TM','Home tasks','home tasks','Things to do at home and in the garden.',x'01a223b15dcb7c3f90dc0b3ccc64e280','green','rocket','active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',5,1795895156171,1795895157827,NULL,NULL,NULL,NULL);
INSERT INTO "projects" VALUES(x'01a223b15e167a0abf1c088870668269',NULL,'i001','ACM','Acme website','acme website','',NULL,'blue',NULL,'active','{"board":true,"gantt":true,"list":true,"time":true,"wiki":true}',2,1795895156246,1795895156550,NULL,NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15dcb7671b7017e9ecad8725a',x'01a223b15dcb7e0bb7758ab3ede25fa6','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15dcb7243af074173f86ce4d2',x'01a223b15dcb7e0bb7758ab3ede25fa6','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15dcb7b4784ca3f35e7e9888a',x'01a223b15dcb7e0bb7758ab3ede25fa6','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15dcb74ea88b65ecbc30e6b1a',x'01a223b15dcb7e0bb7758ab3ede25fa6','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15dcb73d085611ecad2d2a62b',x'01a223b15dcb7e0bb7758ab3ede25fa6','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15e1675419694caa461e0cbf6',x'01a223b15e167a0abf1c088870668269','Backlog','backlog','todo','grey','6',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15e167f5482808ad4c33a197b',x'01a223b15e167a0abf1c088870668269','To do','to do','todo','blue','c',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15e167acdbffabaf535e8f5b6',x'01a223b15e167a0abf1c088870668269','In progress','in progress','in_progress','orange','i',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15e1671a5adb76b067675e69c',x'01a223b15e167a0abf1c088870668269','Review','review','in_progress','purple','o',NULL,NULL,NULL);
INSERT INTO "statuses" VALUES(x'01a223b15e16754c8361b2502b34f9eb',x'01a223b15e167a0abf1c088870668269','Done','done','done','green','u',NULL,NULL,NULL);
INSERT INTO "labels" VALUES(x'01a223b15e52757eb8e1909b9a65ccd9',x'01a223b15dcb7e0bb7758ab3ede25fa6','Urgent','urgent','red','i');
INSERT INTO "tasks" VALUES(x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b15dcb7e0bb7758ab3ede25fa6',1,'Plan the garden','plan the garden','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a223b15fbf7156bb83d3acbce91841',x'01a223b15dcb7671b7017e9ecad8725a',1795895156367,x'01a223b15dcb7a7e9195372df43f2962',3,NULL,'i',NULL,'2026-12-01',120,NULL,1,2,135,NULL,NULL,NULL,1795895156367,'user','You',1795895157593,1795895157714,NULL,NULL,NULL,4,NULL,x'01a223b162a9700d99f3706bcb4bb608',NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a223b15ecb7f9a91063268c203adfa',x'01a223b15dcb7e0bb7758ab3ede25fa6',2,'Buy seeds','buy seeds','',NULL,x'01a223b15dcb7671b7017e9ecad8725a',1795895156427,x'01a223b15dcb7a7e9195372df43f2962',0,x'01a223b15e8f71179c3c1ad1cb26677a','i001',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795895156427,'user','You',1795895156427,1795895156427,NULL,NULL,NULL,1,'i',NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a223b15f0974b2bf7e4b46e4b5b9d7',x'01a223b15dcb7e0bb7758ab3ede25fa6',3,'Fix the fence','fix the fence','',NULL,x'01a223b15dcb73d085611ecad2d2a62b',1795895156938,x'01a223b15dcb7a7e9195372df43f2962',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795895156489,'user','You',1795895156938,1795895156938,1795895156938,NULL,NULL,4,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a223b15f467f7e82a156f2a46c1e72',x'01a223b15e167a0abf1c088870668269',1,'Launch the homepage','launch the homepage','Ship it **soon**.',x'01a223b15f46711694a96fed293388ea',x'01a223b15e1675419694caa461e0cbf6',1795895156550,x'01a223b15e1677b380f5fc95620d937d',0,NULL,'i',NULL,NULL,NULL,NULL,0,0,0,NULL,NULL,NULL,1795895156550,'user','You',1795895156550,1795895156550,NULL,NULL,NULL,1,NULL,NULL,NULL,NULL,NULL);
INSERT INTO "tasks" VALUES(x'01a223b1644371a8931889c27d5020e2',x'01a223b15dcb7e0bb7758ab3ede25fa6',4,'Water the plants','water the plants','',NULL,x'01a223b15dcb7671b7017e9ecad8725a',1795895157827,x'01a223b15dcb7a7e9195372df43f2962',0,NULL,'i002',NULL,'2026-12-02',NULL,NULL,0,0,0,NULL,NULL,NULL,1795895157827,'user','You',1795895157895,1795895157895,NULL,NULL,NULL,2,NULL,NULL,x'01a223b16487778289ffc6ee80d5677a',NULL,NULL);
INSERT INTO "task_labels" VALUES(x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b15e52757eb8e1909b9a65ccd9');
INSERT INTO "task_relations" VALUES(x'01a223b15f817e66b3b32f4edf8646e1',x'01a223b15f0974b2bf7e4b46e4b5b9d7',x'01a223b15e8f71179c3c1ad1cb26677a','blocks',NULL,1795895156609,'user','You');
INSERT INTO "comments" VALUES(x'01a223b15ffc7839a816bdfb39a6ee36',x'01a223b15e8f71179c3c1ad1cb26677a','The neighbours like the garden plan.',NULL,'user','You',NULL,'cli',1795895156732,NULL,NULL,NULL,1);
INSERT INTO "text_revisions" VALUES(x'01a223b15dcb7c3f90dc0b3ccc64e280','project',x'01a223b15dcb7e0bb7758ab3ede25fa6','Things to do at home and in the garden.',NULL,'normal',NULL,'user','You',NULL,1795895156171,NULL);
INSERT INTO "text_revisions" VALUES(x'01a223b15e8f7c5b9ed61499d24ac4bd','task',x'01a223b15e8f71179c3c1ad1cb26677a','Beds, paths and a pond.

- [ ] measure
- [x] sketch',NULL,'normal',NULL,'user','You',NULL,1795895156367,NULL);
INSERT INTO "text_revisions" VALUES(x'01a223b15f46711694a96fed293388ea','task',x'01a223b15f467f7e82a156f2a46c1e72','Ship it **soon**.',NULL,'normal',NULL,'user','You',NULL,1795895156550,NULL);
INSERT INTO "text_revisions" VALUES(x'01a223b15fbf7156bb83d3acbce91841','task',x'01a223b15e8f71179c3c1ad1cb26677a','Beds, paths, a pond and a shed.

- [ ] measure
- [x] sketch',x'01a223b15e8f7c5b9ed61499d24ac4bd','normal',NULL,'user','You',NULL,1795895156671,NULL);
INSERT INTO "time_entries" VALUES(x'01a223b1603c7cd7b753f253c3080fd4',x'01a223b15e8f71179c3c1ad1cb26677a','2026-11-20',90,'First sketch',NULL,'user','You',NULL,1795895156796,NULL,NULL,NULL,1,NULL);
INSERT INTO "time_entries" VALUES(x'01a223b163d27084a6529b0bdd2abf64',x'01a223b15e8f71179c3c1ad1cb26677a','2026-11-21',45,'',NULL,'user','You',NULL,1795895157714,NULL,NULL,NULL,1,x'01a223b1639472a4b6d282dcb2a1955c');
INSERT INTO "timer" VALUES(1,x'01a223b15ecb7f9a91063268c203adfa',1795895157000,'user','You',1795895157000,0,'',NULL,NULL);
INSERT INTO "activity" VALUES(1,x'01a223b15dcb7935a568b04fee328676',1795895156171,'project.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','project',x'01a223b15dcb7e0bb7758ab3ede25fa6','{"fields":{"created":{"after":true},"key":{"after":"TM"},"name":{"after":"Home tasks"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(2,x'01a223b15e1675c3a3a8cbc1c08148f9',1795895156246,'project.create','user','You','cli',NULL,x'01a223b15e167a0abf1c088870668269','project',x'01a223b15e167a0abf1c088870668269','{"fields":{"created":{"after":true},"key":{"after":"ACM"},"name":{"after":"Acme website"}}}','{"set":{"created":null,"key":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(3,x'01a223b15e527c1d9ada320b95bcb5f4',1795895156306,'label.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','label',x'01a223b15e52757eb8e1909b9a65ccd9','{"fields":{"created":{"after":true},"name":{"after":"Urgent"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(4,x'01a223b15e8f7752b57306b8a0148f1d',1795895156367,'task.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15e8f71179c3c1ad1cb26677a','{"fields":{"created":{"after":true},"key":{"after":"TM-1"},"status":{"after":"01a223b1-5dcb-7671-b701-7e9ecad8725a"},"title":{"after":"Plan the garden"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(5,x'01a223b15ecb743991c12d4dbad4428a',1795895156427,'task.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15ecb7f9a91063268c203adfa','{"fields":{"created":{"after":true},"key":{"after":"TM-2"},"status":{"after":"01a223b1-5dcb-7671-b701-7e9ecad8725a"},"title":{"after":"Buy seeds"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(6,x'01a223b15f097df4845abebbdb971bca',1795895156489,'task.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15f0974b2bf7e4b46e4b5b9d7','{"fields":{"created":{"after":true},"key":{"after":"TM-3"},"status":{"after":"01a223b1-5dcb-7671-b701-7e9ecad8725a"},"title":{"after":"Fix the fence"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(7,x'01a223b15f467a3f912707eb35ebf7a7',1795895156550,'task.create','user','You','cli',NULL,x'01a223b15e167a0abf1c088870668269','task',x'01a223b15f467f7e82a156f2a46c1e72','{"fields":{"created":{"after":true},"key":{"after":"ACM-1"},"status":{"after":"01a223b1-5e16-7541-9694-caa461e0cbf6"},"title":{"after":"Launch the homepage"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(8,x'01a223b15f817b21b7cfb0604e195c60',1795895156609,'relation.add','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','relation',x'01a223b15f817e66b3b32f4edf8646e1','{"fields":{"link":{"after":{"from":"01a223b1-5f09-74b2-bf7e-4b46e4b5b9d7","kind":"blocks","to":"01a223b1-5e8f-7117-9c3c-1ad1cb26677a"}}}}','{"set":{"link":null}}',NULL);
INSERT INTO "activity" VALUES(9,x'01a223b15fbf719193a7742975ba0cb0',1795895156671,'task.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15e8f71179c3c1ad1cb26677a','{"fields":{"description":{"after":{"revision":"01a223b1-5fbf-7156-bb83-d3acbce91841"},"before":{"revision":"01a223b1-5e8f-7c5b-9ed6-1499d24ac4bd"}}}}','{"set":{"description":{"revision":"01a223b1-5e8f-7c5b-9ed6-1499d24ac4bd"}}}',NULL);
INSERT INTO "activity" VALUES(10,x'01a223b15ffc77b2af64a676d4d7b071',1795895156732,'comment.add','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','comment',x'01a223b15ffc7839a816bdfb39a6ee36','{"fields":{"body":{"after":"The neighbours like the garden plan."},"created":{"after":true},"task":{"after":"TM-1"}}}','{"set":{"body":null,"created":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(11,x'01a223b1603c797ab92a7bcc8cc06340',1795895156796,'time.log','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','time_entry',x'01a223b1603c7cd7b753f253c3080fd4','{"fields":{"created":{"after":true},"date":{"after":"2026-11-20"},"minutes":{"after":90},"note":{"after":"First sketch"},"task":{"after":"TM-1"}}}','{"set":{"created":null,"date":null,"minutes":null,"note":null,"task":null}}',NULL);
INSERT INTO "activity" VALUES(12,x'01a223b1607b7ff9a0b6dd6cddf31d65',1795895156859,'reminder.set','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15e8f71179c3c1ad1cb26677a','{"fields":{"reminder":{"after":{"at":"2026-11-30T09:00:00.000Z"}}}}','{"set":{"reminder":null}}',NULL);
INSERT INTO "activity" VALUES(13,x'01a223b160ca74e7bfa346a4d3a70a95',1795895156938,'task.move','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15f0974b2bf7e4b46e4b5b9d7','{"fields":{"closed_at":{"after":1795895156938},"rank":{"after":"i","before":"i002"},"status":{"after":"01a223b1-5dcb-73d0-8561-1ecad2d2a62b","before":"01a223b1-5dcb-7671-b701-7e9ecad8725a"}}}','{"set":{"closed_at":null,"rank":"i002","status":"01a223b1-5dcb-7671-b701-7e9ecad8725a"}}',NULL);
INSERT INTO "activity" VALUES(14,x'01a223b161087af8a5a75062eb5d1e68',1795895157000,'timer.start','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','timer',x'01a223b15d7279768ab6ba1d17497bb6','{"fields":{"timer":{"after":{"actor_kind":"user","actor_name":"You","elapsed_ms":0,"note":"","running_since":1795895157000,"started_at":1795895157000,"task":"01a223b1-5ecb-7f9a-9106-3268c203adfa"}}}}','{"set":{"timer":null}}',NULL);
INSERT INTO "activity" VALUES(15,x'01a223b161467de6958dafd71f3ef554',1795895157062,'wiki.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b161467d0692531c2cbcfce760','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(16,x'01a223b1618471a5baec6ba9d377c26f',1795895157124,'wiki.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b16184785ba2a667f22377816c','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(17,x'01a223b161c175648357a33a5a5095a1',1795895157185,'wiki.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b16184785ba2a667f22377816c','{"fields":{"body":{"after":{"revision":"01a223b1-61c1-7ea0-a43a-fcde5c85d03b"},"before":{"revision":"01a223b1-6184-7f03-932f-c8f4f321df52"}}}}','{"set":{"body":{"revision":"01a223b1-6184-7f03-932f-c8f4f321df52"}}}',NULL);
INSERT INTO "activity" VALUES(18,x'01a223b161fd733b8fc239c648e0517f',1795895157245,'wiki.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b161467d0692531c2cbcfce760','{"fields":{"home":{"after":true,"before":false}}}','{"set":{"home":false}}',NULL);
INSERT INTO "activity" VALUES(19,x'01a223b1623773399f12acff453f3d17',1795895157303,'wiki.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b162377895b01e2fdbc33c4363','{"fields":{"created":{"after":true}}}','{"set":{"created":null}}',NULL);
INSERT INTO "activity" VALUES(20,x'01a223b16271760388d3663ec44c4509',1795895157361,'wiki.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','wiki_page',x'01a223b162377895b01e2fdbc33c4363','{"fields":{"template":{"after":true,"before":false}}}','{"set":{"template":false}}',NULL);
INSERT INTO "activity" VALUES(21,x'01a223b162a97d008de5bde0926267ad',1795895157417,'version.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','version',x'01a223b162a9700d99f3706bcb4bb608','{"fields":{"record":{"after":{"created_at":1795895157417,"description":"","due_date":"2027-03-01","name":"Spring","project":"01a223b1-5dcb-7e0b-b775-8ab3ede25fa6","rank":"i","sharing":"none","status":"open","updated_at":1795895157417}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(22,x'01a223b162e575a48d99e6ac327e6c37',1795895157477,'task.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15e8f71179c3c1ad1cb26677a','{"fields":{"fix_version":{"after":"01a223b1-62a9-700d-99f3-706bcb4bb608"}}}','{"set":{"fix_version":null}}',NULL);
INSERT INTO "activity" VALUES(23,x'01a223b1631e7260970f5ed901dc7bd4',1795895157534,'field.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','custom_field',x'01a223b1631e7313895505a431fc841d','{"fields":{"created":{"after":true},"name":{"after":"Cost"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(24,x'01a223b163597a47a8c7ceb398fc365a',1795895157593,'task.update','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b15e8f71179c3c1ad1cb26677a','{"fields":{"cf:01a223b1-631e-7313-8955-05a431fc841d":{"after":12.5}}}','{"set":{"cf:01a223b1-631e-7313-8955-05a431fc841d":null}}',NULL);
INSERT INTO "activity" VALUES(25,x'01a223b163947a91b421c3ff2192190a',1795895157652,'work_kind.create','user','You','cli',NULL,NULL,'work_kind',x'01a223b1639472a4b6d282dcb2a1955c','{"fields":{"record":{"after":{"created_at":1795895157652,"created_by_kind":"user","created_by_name":"You","name":"Digging","updated_at":1795895157652}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(26,x'01a223b163d27708ad290ae506321d06',1795895157714,'time.log','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','time_entry',x'01a223b163d27084a6529b0bdd2abf64','{"fields":{"created":{"after":true},"date":{"after":"2026-11-21"},"minutes":{"after":45},"task":{"after":"TM-1"},"work_kind":{"after":"01a223b1-6394-72a4-b6d2-82dcb2a1955c"}}}','{"set":{"created":null,"date":null,"minutes":null,"task":null,"work_kind":null}}',NULL);
INSERT INTO "activity" VALUES(27,x'01a223b1640b7019817b196f1b34d6c3',1795895157771,'type.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task_type',x'01a223b1640b78ae9bd1ede3c44c87dc','{"fields":{"created":{"after":true},"name":{"after":"Epic"}}}','{"set":{"created":null,"name":null}}',NULL);
INSERT INTO "activity" VALUES(28,x'01a223b16443754ea7ce1cdbdb35b1c0',1795895157827,'task.create','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b1644371a8931889c27d5020e2','{"fields":{"created":{"after":true},"key":{"after":"TM-4"},"status":{"after":"01a223b1-5dcb-7671-b701-7e9ecad8725a"},"title":{"after":"Water the plants"}}}','{"set":{"created":null,"key":null,"status":null,"title":null}}',NULL);
INSERT INTO "activity" VALUES(29,x'01a223b164877a2da0c2c94ad908d7ad',1795895157895,'recurrence.set','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','series',x'01a223b16487778289ffc6ee80d5677a','{"fields":{"record":{"after":{"created_at":1795895157895,"created_by_kind":"user","created_by_name":"You","current":"01a223b1-6443-71a8-9318-89c27d5020e2","made":1,"pattern":{"due_in_days":0,"title":"Water the plants","type":"Task"},"project":"01a223b1-5dcb-7e0b-b775-8ab3ede25fa6","rule":{"create":"on_close","every":"week","from":"schedule","interval":1,"starts":"2026-12-02","weekdays":["wed"]},"updated_at":1795895157895}}}}','{"set":{"record":null}}',NULL);
INSERT INTO "activity" VALUES(30,x'01a223b164877a2da0c2c94ad908d7ad',1795895157895,'recurrence.set','user','You','cli',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','task',x'01a223b1644371a8931889c27d5020e2','{"fields":{"series":{"after":"01a223b1-6487-7782-89ff-c6ee80d5677a"}}}','{"set":{"series":null}}',NULL);
INSERT INTO "search_docs" VALUES(1,'task',x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b15dcb7e0bb7758ab3ede25fa6','Plan the garden','Beds, paths, a pond and a shed.
measure
sketch
',1795895156671);
INSERT INTO "search_docs" VALUES(2,'task',x'01a223b15ecb7f9a91063268c203adfa',x'01a223b15ecb7f9a91063268c203adfa',x'01a223b15dcb7e0bb7758ab3ede25fa6','Buy seeds','',1795895156427);
INSERT INTO "search_docs" VALUES(3,'task',x'01a223b15f0974b2bf7e4b46e4b5b9d7',x'01a223b15f0974b2bf7e4b46e4b5b9d7',x'01a223b15dcb7e0bb7758ab3ede25fa6','Fix the fence','',1795895156489);
INSERT INTO "search_docs" VALUES(4,'task',x'01a223b15f467f7e82a156f2a46c1e72',x'01a223b15f467f7e82a156f2a46c1e72',x'01a223b15e167a0abf1c088870668269','Launch the homepage','Ship it soon.
',1795895156550);
INSERT INTO "search_docs" VALUES(5,'comment',x'01a223b15ffc7839a816bdfb39a6ee36',x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b15dcb7e0bb7758ab3ede25fa6','Plan the garden','The neighbours like the garden plan.
',1795895156732);
INSERT INTO "search_docs" VALUES(6,'wiki',x'01a223b161467d0692531c2cbcfce760',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','Garden notes','The plan is in TM-1. Seeds are on Seeds.
',1795895157062);
INSERT INTO "search_docs" VALUES(7,'wiki',x'01a223b16184785ba2a667f22377816c',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','Seeds','Tomatoes, beans and peas.
',1795895157185);
INSERT INTO "search_docs" VALUES(8,'wiki',x'01a223b162377895b01e2fdbc33c4363',NULL,x'01a223b15dcb7e0bb7758ab3ede25fa6','Meeting notes','Who
What
',1795895157303);
INSERT INTO "search_docs" VALUES(9,'task',x'01a223b1644371a8931889c27d5020e2',x'01a223b1644371a8931889c27d5020e2',x'01a223b15dcb7e0bb7758ab3ede25fa6','Water the plants','',1795895157827);
INSERT INTO "wiki_pages" VALUES(x'01a223b161467d0692531c2cbcfce760',x'01a223b15dcb7e0bb7758ab3ede25fa6',NULL,'i','Garden notes','garden notes','garden-notes',x'01a223b161467ebfa47f4cf71d685a72',0,1795895157062,1795895157245,NULL,NULL,1,0);
INSERT INTO "wiki_pages" VALUES(x'01a223b16184785ba2a667f22377816c',x'01a223b15dcb7e0bb7758ab3ede25fa6',x'01a223b161467d0692531c2cbcfce760','i','Seeds','seeds','seeds',x'01a223b161c17ea0a43afcde5c85d03b',0,1795895157124,1795895157185,NULL,NULL,0,0);
INSERT INTO "wiki_pages" VALUES(x'01a223b162377895b01e2fdbc33c4363',x'01a223b15dcb7e0bb7758ab3ede25fa6',NULL,'i001','Meeting notes','meeting notes','meeting-notes',x'01a223b16237741d969b05e8ff2e865d',0,1795895157303,1795895157361,NULL,NULL,0,1);
INSERT INTO "wiki_revisions" VALUES(x'01a223b161467ebfa47f4cf71d685a72',x'01a223b161467d0692531c2cbcfce760','The plan is in TM-1. Seeds are on [[Seeds]].',NULL,'normal',NULL,'user','You',NULL,1795895157062,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a223b161847f03932fc8f4f321df52',x'01a223b16184785ba2a667f22377816c','Tomatoes and beans.',NULL,'normal',NULL,'user','You',NULL,1795895157124,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a223b161c17ea0a43afcde5c85d03b',x'01a223b16184785ba2a667f22377816c','Tomatoes, beans and peas.',x'01a223b161847f03932fc8f4f321df52','normal',NULL,'user','You',NULL,1795895157185,NULL);
INSERT INTO "wiki_revisions" VALUES(x'01a223b16237741d969b05e8ff2e865d',x'01a223b162377895b01e2fdbc33c4363','## Who

## What',NULL,'normal',NULL,'user','You',NULL,1795895157303,NULL);
INSERT INTO "reminders" VALUES(x'01a223b1607b7131b72ca681ec501b44',x'01a223b15e8f71179c3c1ad1cb26677a',1796029200000,NULL,NULL,'','user','You',1795895156859,NULL,NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a223b161467d0692531c2cbcfce760',0,'wiki','Seeds',NULL,'seeds','seeds','','',NULL);
INSERT INTO "text_links" VALUES('wiki',x'01a223b161467d0692531c2cbcfce760',1,'task','TM-1',NULL,'','','','',1);
INSERT INTO "custom_fields" VALUES(x'01a223b1631e7313895505a431fc841d',x'01a223b15dcb7e0bb7758ab3ede25fa6','Cost','cost','cost','decimal','[]',NULL,'[]',0,'i',1795895157534);
INSERT INTO "custom_values" VALUES(x'01a223b15e8f71179c3c1ad1cb26677a',x'01a223b1631e7313895505a431fc841d',12.5);
INSERT INTO "versions" VALUES(x'01a223b162a9700d99f3706bcb4bb608',x'01a223b15dcb7e0bb7758ab3ede25fa6','Spring','spring','','open',NULL,'2027-03-01','none','i',1795895157417,1795895157417);
INSERT INTO "task_series" VALUES(x'01a223b16487778289ffc6ee80d5677a',x'01a223b15dcb7e0bb7758ab3ede25fa6','{"every":"week","interval":1,"weekdays":["wed"],"starts":"2026-12-02","from":"schedule","create":"on_close"}','{"title":"Water the plants","type":"Task","due_in_days":0}',x'01a223b1644371a8931889c27d5020e2',NULL,1,NULL,1795895157895,'user','You',1795895157895);
INSERT INTO "work_kinds" VALUES(x'01a223b1639472a4b6d282dcb2a1955c','Digging','digging',NULL,1795895157652,'user','You',1795895157652);
INSERT INTO "task_types" VALUES(x'01a223b15dcb7a7e9195372df43f2962',x'01a223b15dcb7e0bb7758ab3ede25fa6','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15dcb765ba1d87ef1a20e8033',x'01a223b15dcb7e0bb7758ab3ede25fa6','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15dcb762388c13fcde4197e1c',x'01a223b15dcb7e0bb7758ab3ede25fa6','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15dcb7aad97a43cd3bb337311',x'01a223b15dcb7e0bb7758ab3ede25fa6','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15e1677b380f5fc95620d937d',x'01a223b15e167a0abf1c088870668269','Task','task','task','blue','7777',1,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15e167d34b2510320f45125ac',x'01a223b15e167a0abf1c088870668269','Bug','bug','bug','red','eeee',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15e167519ad17c02aaee6dd66',x'01a223b15e167a0abf1c088870668269','Feature','feature','feature','green','llll',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b15e1678cb96512bf116b04be0',x'01a223b15e167a0abf1c088870668269','Milestone','milestone','milestone','purple','ssss',0,NULL);
INSERT INTO "task_types" VALUES(x'01a223b1640b78ae9bd1ede3c44c87dc',x'01a223b15dcb7e0bb7758ab3ede25fa6','Epic','epic','epic','grey','ssst',0,NULL);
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
INSERT INTO "fts_words"("fts_words") VALUES('rebuild');
INSERT INTO "fts_grams"("fts_grams") VALUES('rebuild');
PRAGMA user_version = 26;
COMMIT;
