-- Schema version 60: the branch and the tag of the commit of a scan (ADR 0263).
--
-- Next to `commit_hash` the log of the scans keeps where in the history the scan was taken. Both
-- come from a foreign repository and are cleaned before they are stored; no author and no message
-- is kept. Rows of older scans have none.

ALTER TABLE scan_log ADD COLUMN branch TEXT;
ALTER TABLE scan_log ADD COLUMN tag TEXT;
