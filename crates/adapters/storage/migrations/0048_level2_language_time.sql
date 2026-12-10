-- Schema version 48: the time of the run that made each language line (issue #1568).
--
-- A run for one language leaves the lines of the others as they are, so the time of the report
-- is not the time of every line. Lines of earlier scans have none (NULL).

ALTER TABLE level2_languages ADD COLUMN run_at INTEGER;
