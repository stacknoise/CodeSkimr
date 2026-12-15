-- Schema version 56: the violations of the convention check next to the key figures of a scan
-- (ADR 0189 point 5, issue #1457).
--
-- Findings that the baseline does not hold, findings it holds, and of the new ones those of
-- severity error and warning. NULL is "not counted" (a Git project, the check failed, scans before
-- the update), a gap in the chart and never a 0. Numbers only: no path, no name, no source text.

ALTER TABLE trend_points ADD COLUMN convention_new INTEGER;
ALTER TABLE trend_points ADD COLUMN convention_held INTEGER;
ALTER TABLE trend_points ADD COLUMN convention_errors INTEGER;
ALTER TABLE trend_points ADD COLUMN convention_warnings INTEGER;
