-- Schema version 45: whether a method is an extension method (ADR 0191, amendment of 2026-12-07).
--
-- A static method whose first parameter is the receiver. Rows written before this version are 0
-- (not an extension) until their file is analysed again.

ALTER TABLE symbol_rows ADD COLUMN is_extension INTEGER NOT NULL DEFAULT 0;

DROP VIEW IF EXISTS symbols;
CREATE VIEW symbols AS
SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind,
       s.name AS name, s.qualified_name AS qualified_name, s.parent_id AS parent_id,
       s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line,
       s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column,
       s.signature AS signature, s.doc AS doc, s.origin AS origin, s.is_test AS is_test,
       s.is_entry AS is_entry, s.min_arguments AS min_arguments, s.max_arguments AS max_arguments,
       s.is_extension AS is_extension
FROM files f JOIN symbol_rows s ON s.file_id = f.id;
