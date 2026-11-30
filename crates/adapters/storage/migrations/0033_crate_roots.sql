-- Schema version 33: the packages of a workspace and the module symbol of their root file
-- (ADR 0136).
--
-- A scan of a project with cargo packages writes one row per package. The imports of other
-- packages that name no symbol point to that module; queries count them as uses of the package
-- for which no symbol could be found. The rows go with their snapshot.

CREATE TABLE crate_roots (
    snapshot_id INTEGER NOT NULL REFERENCES snapshots (id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    module_id   INTEGER NOT NULL,
    PRIMARY KEY (snapshot_id, name)
) STRICT, WITHOUT ROWID;
