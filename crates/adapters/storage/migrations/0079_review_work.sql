-- Reviews of a piece of work (ADR 0315, package 5). Appended at the end of the list of migrations.
--
-- A review may belong to a work (`work_id`) and then follow it (`follows_work = 1`): its target is
-- the newest work state. Deleting the work keeps the review, which then belongs to no work.
-- `review_item.state` has a CHECK that SQLite cannot widen without a rebuild of the table, so the
-- objection of a person is a row of its own: an item with a row here counts as objected. The
-- hashes are what the item looked like when the person objected, so "improved" (the symbol changed
-- since) is read from them. "Environment changed" needs the hash of the callees at the tick, which
-- is `review_item.env_hash`.

ALTER TABLE review ADD COLUMN work_id INTEGER REFERENCES agent_work (id) ON DELETE SET NULL;
ALTER TABLE review ADD COLUMN follows_work INTEGER NOT NULL DEFAULT 0 CHECK (follows_work IN (0, 1));

CREATE INDEX review_by_work ON review (work_id);
-- A work has at most one review that follows it.
CREATE UNIQUE INDEX review_follows_work ON review (work_id) WHERE follows_work = 1;

-- "Environment changed": a hash over the direct callees of a ticked symbol at the time of the tick,
-- kept with the item because the work states of that time are hidden by retention.
ALTER TABLE review_item ADD COLUMN env_hash TEXT;

-- A fork point that is an approximation (issue 2580); such a value is tried again at a later state.
ALTER TABLE agent_work ADD COLUMN fork_approx INTEGER NOT NULL DEFAULT 0 CHECK (fork_approx IN (0, 1));

CREATE TABLE review_objection (
    item_id        INTEGER PRIMARY KEY REFERENCES review_item (id) ON DELETE CASCADE,
    kind           TEXT NOT NULL CHECK (kind IN ('wrong', 'unwanted', 'missing_test', 'unclear', 'other')),
    reason         TEXT NOT NULL,
    content_hash   TEXT,
    signature_hash TEXT,
    loc            INTEGER,
    cc             INTEGER,
    author         TEXT,
    created        INTEGER NOT NULL
) STRICT;
