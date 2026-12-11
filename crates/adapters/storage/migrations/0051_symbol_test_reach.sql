-- Schema version 49: which symbols the tests reach, counted with the statistics (ADR 0218).
--
-- One row per symbol that a test reaches through the references of a snapshot: the number of
-- references on the shortest way from a test, whether every reference of that way is certain,
-- the test the way starts at and the symbol after the test. A symbol without a row is not reached.
-- The rows are counted and forgotten together with `symbol_statistics`; numbers and ids only.

CREATE TABLE symbol_test_reach (
    snapshot_id INTEGER NOT NULL,
    symbol_id INTEGER NOT NULL,
    distance INTEGER NOT NULL,
    checked INTEGER NOT NULL,
    test_id INTEGER NOT NULL,
    first_step_id INTEGER NOT NULL,
    PRIMARY KEY (snapshot_id, symbol_id)
) WITHOUT ROWID;
