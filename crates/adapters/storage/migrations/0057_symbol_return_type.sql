-- Schema version 57: the type a function, method or constructor returns (ADR 0231).
--
-- The simple name of the result type as the pack reads it from the declaration; empty where the
-- pack reports none. Rows written before this version have none until their file is analysed
-- again; nothing forces a full scan.

ALTER TABLE symbol_rows ADD COLUMN return_type TEXT;

DROP VIEW IF EXISTS symbols;
CREATE VIEW symbols AS
SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind,
       s.name AS name, s.qualified_name AS qualified_name,
       COALESCE(l.parent_id, s.parent_id) AS parent_id,
       s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line,
       s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column,
       s.signature AS signature, s.doc AS doc, s.origin AS origin, s.is_test AS is_test,
       s.is_entry AS is_entry, s.min_arguments AS min_arguments, s.max_arguments AS max_arguments,
       s.is_extension AS is_extension, s.return_type AS return_type
FROM files f JOIN symbol_rows s ON s.file_id = f.id
LEFT JOIN member_links l ON l.snapshot_id = f.snapshot_id AND l.symbol_id = s.id;
