-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- Working-day calendars and automatic scheduling.
--
-- The workspace's working days of the week are a setting; a project may
-- have its own (`work_days`, a JSON list of days such as ["sun", "mon"]),
-- or none to follow the workspace. Holidays are days off: a holiday
-- without a project is the workspace's, and one with a project adds to the
-- workspace's for that project only. A day is a holiday once per
-- calendar. A holiday is history's `record` field of entity `holiday`, so
-- adding and removing one can be undone; who added it is an actor by kind
-- and name, as everywhere.
--
-- A project that schedules automatically (`auto_schedule`) moves the tasks
-- that depend on a task later, on working days, when that task's dates
-- change; a task scheduled by hand (`schedule_pinned`) never moves that
-- way.

ALTER TABLE projects ADD COLUMN auto_schedule INTEGER NOT NULL DEFAULT 0
  CHECK (auto_schedule IN (0, 1));
ALTER TABLE projects ADD COLUMN work_days TEXT;
ALTER TABLE tasks ADD COLUMN schedule_pinned INTEGER NOT NULL DEFAULT 0
  CHECK (schedule_pinned IN (0, 1));

CREATE TABLE holidays (
  id              BLOB PRIMARY KEY CHECK (length(id) = 16),
  project_id      BLOB REFERENCES projects (id) ON DELETE CASCADE,
  day             TEXT NOT NULL CHECK (length(day) = 10),
  name            TEXT NOT NULL CHECK (length(name) <= 200),
  created_at      INTEGER NOT NULL,
  created_by_kind TEXT NOT NULL CHECK (created_by_kind IN ('user', 'agent', 'automation')),
  created_by_name TEXT NOT NULL
) STRICT;

CREATE UNIQUE INDEX holidays_day ON holidays (ifnull(project_id, x''), day);
