-- Schema version 75: the check data of the files (ADR 0303, issue #1842).
--
-- The convention step after a scan needs, for every file, what the rules read of its functions:
-- place, lines, complexity, parameters, literals. The scan derives that while it analyses the file
-- and keeps it here, so that the step evaluates the rules and does not read the files again. A row
-- belongs to a path and a content, not to a snapshot: an unchanged file shares its row with every
-- snapshot, and only a changed file adds one. `analysis_key` holds what the data depends on besides
-- the content (version of the program, settings of the analysis); a row of another key is not
-- used. `data` is a block that the program wrote and reads (a format byte first); no source text.
CREATE TABLE file_check_data (
    path TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    analysis_key TEXT NOT NULL,
    data BLOB NOT NULL,
    PRIMARY KEY (path, content_hash, analysis_key)
) WITHOUT ROWID;
