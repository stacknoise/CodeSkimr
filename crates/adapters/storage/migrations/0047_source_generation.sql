-- Schema version 47: a counter of the source of a project (ADR 0203).
--
-- `projects.source_generation` rises by one whenever the kind, the location or the branch of the
-- source really change. The consent of level 2 and the container choice (engine and release of a
-- root daemon) carry the counter they were written under and count only while it is the one of the
-- project: a project that is pointed at another source and back does not get them again.
-- Rows that exist now keep what the owner decided: every counter starts at 0 and the two are equal.

ALTER TABLE projects ADD COLUMN source_generation INTEGER NOT NULL DEFAULT 0;
ALTER TABLE level2_consent ADD COLUMN source_generation INTEGER NOT NULL DEFAULT 0;
ALTER TABLE level2_container ADD COLUMN source_generation INTEGER NOT NULL DEFAULT 0;
