-- Schema version 59: only known origins in `annotation.origin` (issue 1914).
--
-- SQLite cannot add a CHECK to a column that exists, and a rebuild of the table would touch its
-- baselines and alerts. Two triggers refuse an unknown value instead, on insert and on update;
-- the allowed values are the ones of `AnnotationOrigin`.

CREATE TRIGGER annotation_origin_insert BEFORE INSERT ON annotation
WHEN NEW.origin NOT IN ('user', 'ai_review')
BEGIN
    SELECT RAISE(ABORT, 'annotation.origin');
END;

CREATE TRIGGER annotation_origin_update BEFORE UPDATE OF origin ON annotation
WHEN NEW.origin NOT IN ('user', 'ai_review')
BEGIN
    SELECT RAISE(ABORT, 'annotation.origin');
END;
