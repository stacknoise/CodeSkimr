-- Schema version 70: the knowledge distribution per module (ADR 0263, package 5).
--
-- One row in `git_knowledge_state` (the head the files were blamed at, the depth, when, whether the
-- result is partial), one row per module in `git_knowledge_modules` with its lines, the lines of
-- nobody and the bus factor, and one row per module and person in `git_knowledge_persons`. A person
-- is only a key of `git_authors`, never a name. With the author display "Off" there are no person
-- rows; "Delete history" empties all three tables.

CREATE TABLE git_knowledge_state (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    head TEXT NOT NULL,
    depth_months INTEGER NOT NULL,
    computed INTEGER NOT NULL,
    partial INTEGER NOT NULL,
    files_left_out INTEGER NOT NULL
) WITHOUT ROWID;

CREATE TABLE git_knowledge_modules (
    name TEXT NOT NULL PRIMARY KEY,
    lines INTEGER NOT NULL,
    files INTEGER NOT NULL,
    files_left_out INTEGER NOT NULL,
    nobody_lines INTEGER NOT NULL,
    bus_factor INTEGER
) WITHOUT ROWID;

CREATE TABLE git_knowledge_persons (
    module TEXT NOT NULL REFERENCES git_knowledge_modules (name) ON DELETE CASCADE,
    author_key TEXT NOT NULL REFERENCES git_authors (key),
    lines INTEGER NOT NULL,
    PRIMARY KEY (module, author_key)
) WITHOUT ROWID;
