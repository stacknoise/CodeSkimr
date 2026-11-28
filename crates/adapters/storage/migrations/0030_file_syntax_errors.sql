-- Schema version 30: files that the parser read with syntax errors (PRS-103, issue #713).
-- 1 for a file whose syntax tree holds an error node: symbols and usages after the error may be
-- missing. The flag belongs to the file row, so a file that an incremental scan does not analyse
-- again keeps it when the row is carried over. Rows of earlier snapshots read as 0.

ALTER TABLE files ADD COLUMN syntax_errors INTEGER NOT NULL DEFAULT 0;
