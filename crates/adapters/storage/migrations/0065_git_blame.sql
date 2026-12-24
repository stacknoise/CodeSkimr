-- Schema version 65: the blame of the files that someone opened (ADR 0263, package 3d).
--
-- One row a file in `git_blame_files` (the commit it was blamed at, the number of its lines and
-- when), and the runs of lines in `git_blame_hunks`. An author key is null where no person counts
-- (older than the depth of the history, or a bot). "Delete history" empties both tables.

CREATE TABLE git_blame_files (
    path TEXT NOT NULL PRIMARY KEY,
    head TEXT NOT NULL,
    lines INTEGER NOT NULL,
    blamed INTEGER NOT NULL
) WITHOUT ROWID;

CREATE TABLE git_blame_hunks (
    path TEXT NOT NULL REFERENCES git_blame_files (path) ON DELETE CASCADE,
    first_line INTEGER NOT NULL,
    lines INTEGER NOT NULL,
    author_key TEXT REFERENCES git_authors (key),
    PRIMARY KEY (path, first_line)
) WITHOUT ROWID;
