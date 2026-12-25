-- Schema version 70 (file 0071; 0067 stays a gap): an index on the ticket of a commit (issue #2198).
--
-- The questions "which commits belong to ticket X" (`git_history.ticket`, `ticket_symbols`) read
-- `git_tickets` by `ticket`, but only the primary key (commit_hash, ticket) existed, so every such
-- question scanned the whole table.

CREATE INDEX git_tickets_ticket ON git_tickets (ticket);
