-- Schema version 43: the number of arguments of a call, kept with the name as written (ADR 0191).
--
-- NULL means "not known" (a pack that does not report it, a name that is no call, a row written
-- before this version): such a name is resolved as before and no candidate is dropped for it.

ALTER TABLE pending_references ADD COLUMN arguments INTEGER;
