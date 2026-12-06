-- Schema version 43: the history of every file across the scans, kept for good (ADR 0194).
--
-- One small row for a file in every scan in which its content hash differs from the newest row of
-- the same path in the same project, and one for the first sighting of a path (`baseline = 1`,
-- which is not a change). Numbers and paths only, no source text. Like `trend_points` the rows do
-- NOT belong to a snapshot: `snapshot_id` is a plain number without a foreign key, so the
-- retention, the hiding of a snapshot and the sweep (ADR 0179) never touch them. They go only with
-- their project (`ON DELETE CASCADE`).

CREATE TABLE file_trend (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    snapshot_id INTEGER NOT NULL,
    created INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    loc INTEGER NOT NULL,
    cc_max INTEGER NOT NULL,
    baseline INTEGER NOT NULL
) STRICT;

CREATE INDEX file_trend_by_path ON file_trend (project_id, path, id);
CREATE INDEX file_trend_by_scan ON file_trend (project_id, created);
