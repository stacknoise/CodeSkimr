-- Schema version 44: the number of arguments of a call, kept with the name as written (ADR 0191).
--
-- NULL means "not known" (a pack that does not report it, a name that is no call, a row written
-- before this version): such a name is resolved as before and no candidate is dropped for it.

ALTER TABLE pending_references ADD COLUMN arguments INTEGER;

-- The fewest and the most arguments a call of a function, method or constructor can pass, computed
-- by the pack (ADR 0191). NULL: not known, or no upper limit (`max_arguments` of a variadic one);
-- such a symbol is never dropped from the candidates of a call.
ALTER TABLE symbol_rows ADD COLUMN min_arguments INTEGER;
ALTER TABLE symbol_rows ADD COLUMN max_arguments INTEGER;

DROP VIEW IF EXISTS symbols;
CREATE VIEW symbols AS
SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind,
       s.name AS name, s.qualified_name AS qualified_name, s.parent_id AS parent_id,
       s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line,
       s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column,
       s.signature AS signature, s.doc AS doc, s.origin AS origin, s.is_test AS is_test,
       s.is_entry AS is_entry, s.min_arguments AS min_arguments, s.max_arguments AS max_arguments
FROM files f JOIN symbol_rows s ON s.file_id = f.id;
