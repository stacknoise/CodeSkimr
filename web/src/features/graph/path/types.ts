import type { PlaceOut } from "../../sequence/types";

/** One call of a path (`Step` in crates/screens/src/symbol_path.rs). */
export interface StepOut {
  caller: PlaceOut;
  callee: PlaceOut;
  path: string;
  line: number;
  /** How the callee is used: `call`, `read`, `write` or `type_use`. */
  kind: string;
  confidence: string;
  verified: boolean;
  alternatives: PlaceOut[];
}

/** One path, shortest first. */
export interface RouteOut {
  length: number;
  confidence: string;
  presumed_steps: number;
  layers: string[];
  steps: StepOut[];
}

/** The answer of `symbols.path`. */
export interface PathAnswer {
  snapshot: number;
  from: PlaceOut;
  to: PlaceOut;
  depth: number;
  routes: RouteOut[];
  cut: boolean;
}

/** A symbol picked as one end of a path. */
export interface PathEnd {
  id: number;
  name: string;
}

/** One symbol a path can lead to or from (`Reach` in crates/screens/src/symbol_path_reach.rs). */
export interface ReachItem {
  id: number;
  name: string;
  qualified_name: string;
  kind: string;
  path: string;
  parent: number | null;
  distance: number;
  confidence: string;
}

/** The answer of `symbols.path_reach`. */
export interface ReachAnswer {
  snapshot: number;
  depth: number;
  symbols: ReachItem[];
  cut: boolean;
}
