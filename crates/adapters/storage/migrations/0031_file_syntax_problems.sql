-- Schema version 31: the places where the parser read a file with syntax errors (PRS-103).
-- One row per problem: `kind` is `unexpected` (an ERROR node) or `missing` (a MISSING node),
-- `detail` the token the grammar expects or the start of the unexpected text, `snippet` the line.
-- The rows belong to the file row of their snapshot, so an incremental scan copies them with the
-- files it carries over. Files of earlier snapshots keep the flag `files.syntax_errors` and have
-- no rows here; the next scan that reads them again fills them.

CREATE TABLE file_syntax_problems (
    snapshot_id  INTEGER NOT NULL,
    file_id      INTEGER NOT NULL,
    ordinal      INTEGER NOT NULL,
    kind         TEXT NOT NULL,
    start_line   INTEGER NOT NULL,
    start_column INTEGER NOT NULL,
    detail       TEXT NOT NULL,
    snippet      TEXT NOT NULL,
    PRIMARY KEY (snapshot_id, file_id, ordinal),
    FOREIGN KEY (snapshot_id, file_id) REFERENCES files (snapshot_id, id) ON DELETE CASCADE
) STRICT;
