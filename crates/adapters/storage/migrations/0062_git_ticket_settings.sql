-- Schema version 62: the ticket patterns and the link template of the Git history (ADR 0263,
-- package 3b).
--
-- One row at most. `patterns` holds one regular expression a line (empty: the built-in rule, `#123`
-- and `KEY-123`); `link` is the template with `{id}` (empty: no link). Both are set on the screen
-- only and are checked before they are stored. "Delete history" leaves them as they are.

CREATE TABLE git_ticket_settings (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    patterns TEXT NOT NULL,
    link TEXT NOT NULL
);
