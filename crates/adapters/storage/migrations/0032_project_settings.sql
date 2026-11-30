-- Schema version 32: settings of one project that belong to the machine, not to the code
-- (ADR 0133).
--
-- Today the only key is `retention_count`: how many scans the project keeps. A project without
-- the key uses `snapshots.retention_count`. The table lives in the file of the project, so
-- removing the project removes the values, and a scan never touches them.

CREATE TABLE project_settings (
    key TEXT NOT NULL PRIMARY KEY,
    value INTEGER NOT NULL
) WITHOUT ROWID;
