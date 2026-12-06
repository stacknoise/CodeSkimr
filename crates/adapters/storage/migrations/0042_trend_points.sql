-- Schema version 42: the key figures of every scan, kept for good (ADR 0189).
--
-- One small row per scan that wrote a snapshot, and one per scan that found nothing changed (a copy
-- of the figures of the snapshot it confirmed, with the time and commit of that scan). The rows are
-- numbers only: no path, no name, no source text. They do NOT belong to a snapshot: `snapshot_id`
-- is a plain number without a foreign key, so the retention, the hiding of a snapshot and the sweep
-- (ADR 0179) never touch them. They go only with their project (`ON DELETE CASCADE`). The
-- trend view of a later version reads them; nothing reads them yet.

CREATE TABLE trend_points (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    snapshot_id INTEGER NOT NULL,
    created INTEGER NOT NULL,
    commit_hash TEXT,
    mode TEXT NOT NULL,
    program_version TEXT NOT NULL,
    files INTEGER NOT NULL,
    symbols INTEGER NOT NULL,
    refs INTEGER NOT NULL,
    callables INTEGER NOT NULL,
    loc INTEGER NOT NULL,
    cc_sum INTEGER NOT NULL,
    cc_max INTEGER NOT NULL,
    mi_avg REAL,
    ce_sum INTEGER NOT NULL,
    ce_max INTEGER NOT NULL,
    instability_avg REAL,
    syntax_problems INTEGER NOT NULL
) STRICT;

CREATE INDEX trend_points_by_project ON trend_points (project_id, created);
