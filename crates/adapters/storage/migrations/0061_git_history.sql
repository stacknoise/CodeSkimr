-- Schema version 61: the Git history of a project (ADR 0263, package 2).
--
-- Only numbers, paths and commit metadata are stored, never source text. An author is a salted hash
-- of the address (`key`) with a pseudonym; the display name is kept only while the project shows
-- names and is erased when it does not. The salt belongs to the project and never leaves the file.
-- Every table goes with the project, and "delete history" empties all of them.

CREATE TABLE git_salt (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    salt BLOB NOT NULL
);

CREATE TABLE git_authors (
    key TEXT NOT NULL PRIMARY KEY,
    pseudonym TEXT NOT NULL UNIQUE,
    display_name TEXT
) WITHOUT ROWID;

CREATE TABLE git_commits (
    hash TEXT NOT NULL PRIMARY KEY,
    committed INTEGER NOT NULL,
    author_key TEXT NOT NULL REFERENCES git_authors (key),
    subject TEXT NOT NULL,
    branch TEXT
) WITHOUT ROWID;

CREATE INDEX git_commits_committed ON git_commits (committed);

CREATE TABLE git_file_changes (
    commit_hash TEXT NOT NULL REFERENCES git_commits (hash) ON DELETE CASCADE,
    path TEXT NOT NULL,
    added INTEGER NOT NULL,
    removed INTEGER NOT NULL,
    ranges TEXT,
    PRIMARY KEY (commit_hash, path)
) WITHOUT ROWID;

CREATE INDEX git_file_changes_path ON git_file_changes (path);

CREATE TABLE git_tickets (
    commit_hash TEXT NOT NULL REFERENCES git_commits (hash) ON DELETE CASCADE,
    ticket TEXT NOT NULL,
    PRIMARY KEY (commit_hash, ticket)
) WITHOUT ROWID;
