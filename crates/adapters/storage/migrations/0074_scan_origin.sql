-- Schema version 73: every scan names the channel that started it (issue #2355).
--
-- With the version of the program (schema version 35) the list of scans says who scanned with
-- what: `terminal`, `browser`, `watch` or `mcp`. The column is `NULL` for a scan stored before this
-- version, because nobody knows which channel started it.
ALTER TABLE scan_log ADD COLUMN origin TEXT;
