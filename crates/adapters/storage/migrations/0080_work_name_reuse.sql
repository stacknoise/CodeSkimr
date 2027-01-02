-- A branch name can come back after its work ended (ADR 0315, addendum on the reuse of a branch
-- name). Appended at the end of the list of migrations.
--
-- Only a running work keeps its name to itself: the unique index now covers the works that are not
-- `done` or `dropped`, so a new branch with the name of a merged one is a work of its own. A plain
-- index of the same columns serves the lookups by name (the running work, else the newest).
-- `end_commit` is the tip a work ended on, so that the same tip coming back is the same history;
-- it is NULL for a work that ended before this migration and for one whose tip was not known.

DROP INDEX agent_work_by_name;
CREATE UNIQUE INDEX agent_work_running_by_name ON agent_work (project_id, kind, name)
    WHERE phase NOT IN ('done', 'dropped');
CREATE INDEX agent_work_by_name ON agent_work (project_id, kind, name);

ALTER TABLE agent_work ADD COLUMN end_commit TEXT;
