-- Schema version 36: a symbol can be an entry point that the runtime or a framework calls by name
-- (ADR 0151).
--
-- `is_entry` is set by the parse stage for a function or method whose name the pack lists as one
-- that the runtime or a framework calls (`__post_init__`, `async_setup_entry`). Such a symbol has
-- no direct usage in the code and is no unused symbol. The row belongs to its file like every symbol
-- row (ADR 0032). A snapshot written before this version has no mark for any symbol; the naming
-- rules of the packs changed with it, so the next scan after the update is a full one.
ALTER TABLE symbol_rows ADD COLUMN is_entry INTEGER NOT NULL DEFAULT 0;

DROP VIEW IF EXISTS symbols;
CREATE VIEW symbols AS
SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind,
       s.name AS name, s.qualified_name AS qualified_name, s.parent_id AS parent_id,
       s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line,
       s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column,
       s.signature AS signature, s.doc AS doc, s.origin AS origin, s.is_test AS is_test,
       s.is_entry AS is_entry
FROM files f JOIN symbol_rows s ON s.file_id = f.id;
