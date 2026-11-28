-- Schema version 28: the statistics count a usage by where it comes from (issue #639).
--
-- A usage that comes from test code (a symbol that `mark_tests` knows as test code, also a
-- `#[cfg(test)] mod tests` inside a production file) is kept apart from the usages of production
-- code. The columns `certain` and `total` keep counting production code only; `test_certain` and
-- `test_total` count the usages from test code, and the screen adds them when it is asked to include
-- tests. The facets say whether a symbol is used or idle with tests included, too.
--
-- The numbers of every snapshot were counted without this difference, so they are dropped; the
-- statistics screen counts them again when it first opens the project (`snapshot_statistics`
-- says whether they exist).

DELETE FROM symbol_statistics;
DELETE FROM statistics_facets;
DELETE FROM statistics_complexity;
DELETE FROM snapshot_statistics;

ALTER TABLE symbol_statistics ADD COLUMN test_certain INTEGER NOT NULL DEFAULT 0;
ALTER TABLE symbol_statistics ADD COLUMN test_total INTEGER NOT NULL DEFAULT 0;
ALTER TABLE statistics_facets ADD COLUMN used_any INTEGER NOT NULL DEFAULT 0;
ALTER TABLE statistics_facets ADD COLUMN idle_any INTEGER NOT NULL DEFAULT 0;
ALTER TABLE snapshot_statistics ADD COLUMN test_certain_references INTEGER NOT NULL DEFAULT 0;
ALTER TABLE snapshot_statistics ADD COLUMN test_probable_references INTEGER NOT NULL DEFAULT 0;

-- The first rows of the ranking of the most used symbols when tests are included: by the usages of
-- production and test code together.
CREATE INDEX statistics_by_certain_with_tests ON symbol_statistics
    (snapshot_id, (certain + test_certain) DESC, (total + test_total) DESC, place, is_type, test,
     language) WHERE total + test_total > 0;
