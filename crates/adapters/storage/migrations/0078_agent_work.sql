-- Schema version 77: pieces of work that an agent does (ADR 0315, package 2).
--
-- A work is a branch of the Git project or a folder on this machine that a person follows. It has
-- a phase, a fork point (the commit where it left the branch of the project) and the task text,
-- which is text of an agent or a person and never trusted. A work belongs to the project; deleting
-- the project deletes it. Its states are snapshots that carry `work_id`: they are base snapshots
-- (`base_only = 1`, ADR 0305), so the history of the project, the trends and every analysis of the
-- newest state ignore them, and they have a retention of their own.

CREATE TABLE agent_work (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id  INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (kind IN ('branch', 'folder')),
    name        TEXT NOT NULL,
    phase       TEXT NOT NULL CHECK (phase IN ('plan', 'work', 'review', 'done', 'dropped')),
    fork_commit TEXT,
    task_text   TEXT,
    task_source TEXT CHECK (task_source IN ('file', 'person', 'agent')),
    created     INTEGER NOT NULL,
    updated     INTEGER NOT NULL,
    ended       INTEGER
) STRICT;

-- A branch or a folder is followed once per project.
CREATE UNIQUE INDEX agent_work_by_name ON agent_work (project_id, kind, name);

ALTER TABLE snapshots ADD COLUMN work_id INTEGER REFERENCES agent_work (id);
