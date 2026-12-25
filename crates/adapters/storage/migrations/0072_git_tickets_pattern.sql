-- Schema version 71 (file 0072; 0067 stays a gap): which pattern found a ticket (issue #2205).
--
-- The ticket list can be filtered by pattern, so each stored ticket keeps the position of the
-- pattern that found it. With the built-in rule that is 0 for `#123` and 1 for `KEY-123`. A
-- project with patterns of its own cannot be told from the number, so its old rows stay NULL
-- (they show under "all" only) until the tickets are read anew.

ALTER TABLE git_tickets ADD COLUMN pattern INTEGER;

UPDATE git_tickets
SET pattern = CASE WHEN substr(ticket, 1, 1) = '#' THEN 0 ELSE 1 END
WHERE NOT EXISTS (SELECT 1 FROM git_ticket_settings WHERE patterns <> '');
