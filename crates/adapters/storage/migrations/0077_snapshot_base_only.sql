-- Schema version 76: a snapshot can be the base of a comparison and nothing else (ADR 0305).
--
-- A base scan reads an old state of the project (a tag, a branch, a commit) in a work folder, so
-- that a change can be compared with it. Its snapshot is a full scan like every other, but it is
-- not part of the history of the project: the newest snapshot, the previous one, the trends, the
-- hotspots and every analysis of the newest state ignore it. Only the comparison and the list of
-- scans see it. Every snapshot stored before this version is a snapshot of the history.
ALTER TABLE snapshots ADD COLUMN base_only INTEGER NOT NULL DEFAULT 0;
