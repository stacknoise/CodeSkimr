import type { LayerBand, LayerLink, ModuleRow } from "../features/graph/types";

/** A module as the matrix model takes it. */
export const modelRow = (name: string, layer: string | null): ModuleRow => ({
  name,
  layer,
  incoming: 0,
  outgoing: 0,
  stability: null,
  types: 1,
  files: 1,
  in_cycle: false,
  violations: 0,
});

/** A dependency of count 1 (or `count`), with flags. */
export const modelLink = (
  from: string,
  to: string,
  count = 1,
  flags: Partial<LayerLink> = {},
): LayerLink => ({ from, to, count, violates_layering: false, in_cycle: false, ...flags });

/** The layers "app" above "data". */
export const BANDS: LayerBand[] = [
  { name: "app", rank: 0, y: 0, height: 10 },
  { name: "data", rank: 1, y: 10, height: 10 },
];
