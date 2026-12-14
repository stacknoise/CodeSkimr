-- Schema version 55 (file number 0055): whether the count of what the tests reach failed.
--
-- A count of the reach that fails is only logged, and the statistics and the scan go on. This
-- flag keeps the failure with the counted numbers, so that the Tests page, the console, the
-- REST answer and the MCP tool can tell "the count failed" from a real "not reached". Numbers
-- counted so far did not fail.

ALTER TABLE snapshot_statistics ADD COLUMN reach_failed INTEGER NOT NULL DEFAULT 0;
