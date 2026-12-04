-- Schema version 40: the statistics keep the references per language (ADR 0184).
--
-- The screens Rules and Layers say how much of the result stands on certain references, and for
-- which language. The sums per language are counted with the other numbers of a snapshot; a
-- snapshot counted before this version has no rows here and shows no bar per language until its
-- numbers are counted again (a new scan, or a change of the test folders).

CREATE TABLE statistics_languages (
    snapshot_id INTEGER NOT NULL,
    language TEXT NOT NULL,
    certain INTEGER NOT NULL,
    probable INTEGER NOT NULL,
    test_certain INTEGER NOT NULL,
    test_probable INTEGER NOT NULL
);
CREATE INDEX statistics_languages_by_snapshot ON statistics_languages (snapshot_id);
