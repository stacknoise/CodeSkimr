-- Schema version 37: instructions for agents and their proposals (ADR 0153).
-- They belong to the project, not to a snapshot: a scan and the retention of snapshots never touch
-- them, and removing the project removes its file and with it its instructions.
-- `revision` counts the changes of the text (the conflict check and the approval compare it); there
-- is no history. `origin` is set by the server. A proposal for a new document is a row of
-- `instruction` with the status `proposed`; a proposal for a document that has approved text is a
-- row of `instruction_proposal` and never replaces `instruction.body`.

CREATE TABLE instruction (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL,
    scope_kind  TEXT NOT NULL,
    scope_name  TEXT NOT NULL,
    visibility  TEXT NOT NULL,
    status      TEXT NOT NULL,
    origin      TEXT NOT NULL,
    author_name TEXT NOT NULL,
    source_path TEXT,
    source_hash TEXT,
    reason      TEXT,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    revision    INTEGER NOT NULL
) STRICT;

CREATE TABLE instruction_proposal (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    instruction_id INTEGER NOT NULL REFERENCES instruction (id) ON DELETE CASCADE,
    title          TEXT NOT NULL,
    body           TEXT NOT NULL,
    author_name    TEXT NOT NULL,
    reason         TEXT,
    created_at     INTEGER NOT NULL,
    revision       INTEGER NOT NULL,
    base_revision  INTEGER NOT NULL
) STRICT;

-- At most one open proposal per document and author name; a new one replaces the old one.
CREATE UNIQUE INDEX instruction_proposal_one_per_author
    ON instruction_proposal (instruction_id, author_name);
-- The limits count proposals per author name.
CREATE INDEX instruction_proposal_by_author ON instruction_proposal (author_name);
CREATE INDEX instruction_by_status ON instruction (status, author_name);
