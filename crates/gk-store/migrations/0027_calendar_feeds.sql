-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- Calendar feeds: each person's own list of `.ics` files that a calendar
-- program can subscribe to. A feed is a query and its options; the program
-- holding the jobs lock writes each enabled feed's file when its tasks
-- change. The folder is one the person chose (NULL: the workspace's
-- `exports` folder). Feeds belong to a person, as drafts do: they are not
-- history and are not exported.
--
-- `plaintext_ok` records that the person allowed a feed with titles for an
-- encrypted workspace, whose feed file is not encrypted.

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
CREATE INDEX calendar_feeds_owner ON calendar_feeds (actor_kind, actor_name);
