-- Reviews of a piece of work (ADR 0315, package 5). Appended at the end of the list of migrations.
--
-- A review may belong to a work (`work_id`) and then follow it (`follows_work = 1`): its target is
-- the newest work state. Deleting the work keeps the review, which then belongs to no work.
-- `review_item.state` has a CHECK that SQLite cannot widen without a rebuild of the table, so the
-- objection of a person is a row of its own: an item with a row here counts as objected. The
-- hashes are what the item looked like when the person objected, so "improved" (the symbol changed
-- since) and "environment changed" are read from them and are not stored.

ALTER TABLE review ADD COLUMN work_id INTEGER REFERENCES agent_work (id) ON DELETE SET NULL;
ALTER TABLE review ADD COLUMN follows_work INTEGER NOT NULL DEFAULT 0 CHECK (follows_work IN (0, 1));

CREATE INDEX review_by_work ON review (work_id);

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
