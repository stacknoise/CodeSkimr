-- Schema version 35: every scan names the version of the program that made it.
--
-- A project file is read by builds of different versions; when a result looks wrong, the version
-- that produced it is the first thing to ask for. The column is `NULL` for a scan stored before this
-- version, because nobody knows which program made it.
ALTER TABLE scan_log ADD COLUMN program_version TEXT;
