-- Schema version 49: the figures of the architecture drift next to the key figures of a scan
-- (ADR 0219).
--
-- Layer violations (new and old burdens), rings of modules and the digest of the rules they were
-- judged by. NULL is "could not be counted" (no layers, the cycle rule is off), a gap in the chart
-- and never a 0. Points of scans before the update stay NULL. Numbers and a digest only.

ALTER TABLE trend_points ADD COLUMN layer_violations_new INTEGER;
ALTER TABLE trend_points ADD COLUMN layer_violations_old INTEGER;
ALTER TABLE trend_points ADD COLUMN module_cycles INTEGER;
ALTER TABLE trend_points ADD COLUMN rules_digest TEXT;
