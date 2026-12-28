-- Schema version 75: the decisions of people on instructions are kept in the project file (issue #2111).
--
-- Approving or rejecting a proposal changes or deletes it, so nothing was left to show what was
-- decided. Each decision adds a row with the title as the agent wrote it (already masked when the
-- proposal was stored) and the result; no text and no name of a person. The newest rows are kept,
-- the store trims the rest in the same transaction.
CREATE TABLE instruction_decision (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    result TEXT NOT NULL CHECK (result IN ('approved', 'rejected')),
    decided_at INTEGER NOT NULL
);
