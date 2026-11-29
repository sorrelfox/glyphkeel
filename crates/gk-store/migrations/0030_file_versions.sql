-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Glyphkeel contributors
--
-- Versions of attached files.
--
-- Every attachment has one or more versions, numbered from 1, each with its
-- own stored file (a blob), size, type, image size, who uploaded it and
-- when. `attachments.version_id` names the current version, and the
-- attachment row keeps a copy of that version's content columns (`sha256`,
-- `size`, `mime`, `width`, `height`), so everything that shows, searches or
-- covers with an attachment keeps reading the attachment row. Versions with
-- the same content share their blob, like attachments do.
--
-- Restoring an earlier version adds it again as a new version: history is
-- never rewritten. A version goes to the trash on its own (`deleted_at`,
-- `deleted_group`) when the workspace keeps fewer versions than a file has,
-- or when its upload is undone; a version is deleted for good only by a
-- purge or by deleting it on purpose. The current version is never in the
-- trash.
--
-- Every attachment already here gets its version 1 from its own row. A new
-- attachment row without a version gets it the same way, from the trigger,
-- so every place that attaches files keeps working unchanged.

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
CREATE INDEX attachment_versions_blob  ON attachment_versions (sha256);
CREATE INDEX attachment_versions_trash ON attachment_versions (deleted_group)
  WHERE deleted_at IS NOT NULL;

ALTER TABLE attachments ADD COLUMN version_id BLOB
  CHECK (version_id IS NULL OR length(version_id) = 16);

-- A version's ID keeps the time part of its attachment's ID (the first six
-- bytes of a UUIDv7) and is random after it.
INSERT INTO attachment_versions (id, attachment_id, number, mime, size, sha256, width, height,
                                 actor_kind, actor_name, created_at)
SELECT unhex(substr(hex(id), 1, 12) || hex(randomblob(10))), id, 1, mime, size, sha256, width, height,
       actor_kind, actor_name, created_at
  FROM attachments;
UPDATE attachments SET version_id = (SELECT v.id FROM attachment_versions v
                                      WHERE v.attachment_id = attachments.id AND v.number = 1);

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
