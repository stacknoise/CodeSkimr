-- Schema version 66: a release is a snapshot with a name (ADR 0290, package 1).
--
-- `release_name` is null for an ordinary snapshot; a named one is unique within its project as
-- long as it is not hidden for deletion (`expired`). `release_note` is one optional line.

ALTER TABLE snapshots ADD COLUMN release_name TEXT;
ALTER TABLE snapshots ADD COLUMN release_note TEXT;

CREATE UNIQUE INDEX snapshots_release_name ON snapshots (project_id, release_name)
    WHERE release_name IS NOT NULL AND expired = 0;
