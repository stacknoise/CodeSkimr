-- Schema version 68: the explanations that agents write about symbols (ADR 0292).
--
-- One row a symbol: the qualified name, the path of its file and its signature (which tells
-- overloads apart) say where it belongs, because the ids of symbols change from scan to scan.
-- `content_hash` is the hash of the symbol in the scan the text was written for; a symbol with
-- another hash now has an outdated text. The client name is free text of the client. The table
-- never holds source text. The rows go with the project (cascade); the limit of rows is kept in
-- the write, and a row whose symbol is not in the newest scan any more is deleted by the next
-- write.

CREATE TABLE agent_explanations (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    qualified_name TEXT NOT NULL,
    path TEXT NOT NULL,
    signature TEXT NOT NULL,
    kind TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    body TEXT NOT NULL,
    change_note TEXT,
    client_name TEXT NOT NULL,
    revision TEXT,
    written_at INTEGER NOT NULL,
    UNIQUE (project_id, qualified_name, path, signature)
);
