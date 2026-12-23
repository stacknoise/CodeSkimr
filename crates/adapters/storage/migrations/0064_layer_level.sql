-- Schema version 64: where a layer stands in the pictures (ADR 0280).
--
-- NULL is a row of its own at the position of the layer in the list, a number from 1 up is the
-- number of the row the layer shares with the layers of the same number, and 0 is the side lane.
-- Layers written before this version have no level; nothing forces a scan.

ALTER TABLE layers ADD COLUMN level INTEGER;
