-- Schema version 53: the time a scan last found the files changed.
--
-- A scan that finds nothing changed moves `scanned_at` but not this time, so a level 2 result
-- that is newer than the last change is not shown as older than the last scan. Reports stored
-- so far take the time of their scan.

ALTER TABLE scan_reports ADD COLUMN changed_at INTEGER NOT NULL DEFAULT 0;
UPDATE scan_reports SET changed_at = scanned_at;
