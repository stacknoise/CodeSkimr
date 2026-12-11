-- Schema version 46: the type of a member that is written apart from it, per snapshot (issue #1320).
--
-- The rows of `symbol_rows` are shared by every snapshot that holds their file, so a parent in
-- another file may not be written into them: that file may be missing from another snapshot. The
-- link lives here, with the snapshot, and the view `symbols` shows it as the parent.

CREATE TABLE member_links (
    snapshot_id INTEGER NOT NULL REFERENCES snapshots (id) ON DELETE CASCADE,
    symbol_id   INTEGER NOT NULL,
    parent_id   INTEGER NOT NULL,
    PRIMARY KEY (snapshot_id, symbol_id)
) STRICT, WITHOUT ROWID;

DROP VIEW IF EXISTS symbols;
CREATE VIEW symbols AS
SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind,
       s.name AS name, s.qualified_name AS qualified_name,
       COALESCE(l.parent_id, s.parent_id) AS parent_id,
       s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line,
       s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column,
       s.signature AS signature, s.doc AS doc, s.origin AS origin, s.is_test AS is_test,
       s.is_entry AS is_entry, s.min_arguments AS min_arguments, s.max_arguments AS max_arguments,
       s.is_extension AS is_extension
FROM files f JOIN symbol_rows s ON s.file_id = f.id
LEFT JOIN member_links l ON l.snapshot_id = f.snapshot_id AND l.symbol_id = s.id;
