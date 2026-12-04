-- Schema version 41: what the owner chose for the container of level 2 in one project
-- (ADR 0138, points 2 and 4).
--
-- A project without a row has no engine chosen, so no container run. `root_release` says the owner
-- released a daemon that runs as root for `engine`. Like the consent, the row is bound to the
-- source the project had when the owner wrote it (kind, location, branch): a project that is
-- pointed at another repository or folder has no choice again.

CREATE TABLE level2_container (
    project_id INTEGER PRIMARY KEY REFERENCES projects (id) ON DELETE CASCADE,
    engine TEXT NOT NULL,
    root_release INTEGER NOT NULL,
    source_kind TEXT NOT NULL,
    location TEXT NOT NULL,
    branch TEXT NOT NULL
);
