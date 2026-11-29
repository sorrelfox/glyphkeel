-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- A project's wiki can be kept in a folder of Markdown files ("docs as
-- code"). Which folder, and whether edits there are read back, is the
-- person's setting on their own computer (in their personal settings, not
-- here), with an ID of its own for each mirror. The workspace keeps only
-- what each mirror last did, under that ID: another computer, or a copy of
-- the workspace, has no such setting, so it writes nowhere.
--
-- Both tables are derived, like the search index, and not recorded in
-- history. `wiki_mirror_files` is what a mirror last wrote or read at each
-- path, so it can tell an edit made outside from its own writing and never
-- replaces or removes a file it didn't write; the revision is the page's
-- text the file holds, the base for merging an edit made outside.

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

CREATE INDEX wiki_mirror_files_page ON wiki_mirror_files (page_id) WHERE page_id IS NOT NULL;
