-- Reviews of a change (ADR 0291, stage 1). The file number is 69; the schema version counts the
-- entries of the list of migrations, and this one is appended at its end.
--
-- A review belongs to the project and not to a snapshot: no column here is a foreign key to a
-- snapshot, so retention and the manual deleting of snapshots do not touch it, and deleting a
-- project deletes it. The scope names the snapshots by id and keeps a text that names the base and
-- the target (a release name or a commit), because a snapshot may be deleted later. An item is a
-- symbol (kind, qualified name and parameter types, joined with the unit separator U+001F, as for
-- annotations) or a file (its path in `target_name`).

CREATE TABLE review (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id       INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name             TEXT NOT NULL,
    base_snapshot    INTEGER NOT NULL,
    target_snapshots TEXT NOT NULL,
    base_label       TEXT,
    target_label     TEXT,
    author           TEXT NOT NULL,
    created          INTEGER NOT NULL,
    updated          INTEGER NOT NULL
) STRICT;

-- The name is unique within a project.
CREATE UNIQUE INDEX review_by_name ON review (project_id, name);

CREATE TABLE review_item (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    review_id      INTEGER NOT NULL REFERENCES review (id) ON DELETE CASCADE,
    item_kind      TEXT NOT NULL CHECK (item_kind IN ('symbol', 'file')),
    target_kind    TEXT NOT NULL,
    target_name    TEXT NOT NULL,
    target_params  TEXT NOT NULL,
    state          TEXT NOT NULL CHECK (state IN ('open', 'checked', 'later')),
    freshness      TEXT NOT NULL CHECK (freshness IN ('current', 'content', 'signature', 'both', 'gone')),
    content_hash   TEXT,
    signature_hash TEXT,
    loc            INTEGER,
    cc             INTEGER,
    checked_at     INTEGER,
    author         TEXT,
    note           TEXT
) STRICT;

-- One row per symbol or file of a review; list by state.
CREATE UNIQUE INDEX review_item_by_target
    ON review_item (review_id, item_kind, target_kind, target_name, target_params);
CREATE INDEX review_item_by_state ON review_item (review_id, state);
