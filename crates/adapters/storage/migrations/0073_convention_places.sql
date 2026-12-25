-- Schema version 72 (file 0073; 0067 stays a gap): where the findings of the convention check sat
-- in a scan (issue #2342, ADR 0291, reason `new_finding`).
--
-- The step after a scan stores, for the findings that the baseline did not hold, the file and the
-- last part of the name of the function. A comparison asks which findings the target has that the
-- base did not have. `convention_checked` tells that the step ran for the snapshot: a snapshot
-- without a row there was not checked (written before this version, a Git project, a failed
-- check), which is not the same as a check that found nothing. Unlike `trend_points`, which are
-- numbers only and outlive the snapshots, these rows belong to a snapshot like its symbols do and
-- go with it. No source text.

CREATE TABLE convention_checked (
    snapshot_id INTEGER NOT NULL PRIMARY KEY
) WITHOUT ROWID;

CREATE TABLE convention_places (
    snapshot_id INTEGER NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (snapshot_id, path, name)
) WITHOUT ROWID;
