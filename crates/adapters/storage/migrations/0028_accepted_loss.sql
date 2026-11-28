-- Schema version 28: a dismissed loss of a critical symbol (issue #616, addendum to ADR 0068).
-- `accepted_loss` is the kind of the alert (`removed` or `orphaned`) that the user dismissed while the
-- symbol was gone, `accepted_closest` the closest symbol it named. Both are NULL while no loss is
-- accepted. A scan that finds the symbol lost in the same way raises no new alert; the columns are
-- cleared when the symbol is found again or the annotation is given another target.

ALTER TABLE annotation ADD COLUMN accepted_loss TEXT;
ALTER TABLE annotation ADD COLUMN accepted_closest TEXT;
