-- Schema version 39: the snapshots beyond the retention are hidden first and deleted afterwards
-- (ADR 0179, issue #808). `expired` is 1 for a snapshot that the retention gave up: no list, history
-- or comparison shows it any more, and a sweep after the commit of the scan deletes its rows in
-- short writes. A sweep that was interrupted (the program ended) is finished by the next scan.
-- There is no way back: an older build that meets this file stops with `SchemaTooNew`.

ALTER TABLE snapshots ADD COLUMN expired INTEGER NOT NULL DEFAULT 0;
