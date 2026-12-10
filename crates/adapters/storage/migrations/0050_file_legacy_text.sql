-- Schema version 50: files read as Windows-1252 (ADR 0214, PRS-105).
--
-- `files.legacy_text` is 1 for a file that is neither UTF-8 nor UTF-16 and was read as
-- Windows-1252; an incremental scan takes it over with the file. Rows that exist now were all
-- read as UTF-8 or UTF-16 (a file that was neither was left out), so they start at 0.

ALTER TABLE files ADD COLUMN legacy_text INTEGER NOT NULL DEFAULT 0;
