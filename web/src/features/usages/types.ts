import type { ScanReport } from "../../shared/project/report";
/** A symbol on the screen. */
export interface Place {
  id: number;
  qualified_name: string;
  kind: string;
  layer: string | null;
  /** The line of the file (counted from 1) that the jump to the explorer shows, if the place
   * comes with one. */
  line?: number | null;
}

/** One place where the symbol is used. */
export interface Hit {
  depth: number;
  kind: string;
  confidence: string;
  /** Whether level 2 produced the reference. */
  verified: boolean;
  path: string;
  line: number;
  from: Place;
  to: Place;
}

/** A symbol at the other end of a bridge rule (ADR 0126): declared by the project, never found in
 * the code, so it has no line and no confidence. */
export interface BridgeHit {
  rule: string;
  kind: string;
  contract: string;
  path: string;
  other: Place;
  /** The other sub project the symbol lies in; absent for a link inside the project. */
  project?: { id: number; name: string };
}

/** The bridge links of one direction. */
export interface BridgeWalk {
  total: number;
  hits: BridgeHit[];
}

/** The references of one direction. */
export interface Walk {
  total: number;
  hits: Hit[];
}

export interface Summary {
  places: number;
  files: number;
  layers: number;
  verified: number;
  unchecked: number;
  probable: number;
  /** Symbols that use the symbol over a bridge rule; absent in an export of an older version. */
  bridged?: number;
}

export interface Impact {
  total: number;
  public_interfaces: number;
  /** Symbols reached through verified references only. */
  verified: number;
  /** Symbols reached through at least one unchecked reference. */
  unchecked: number;
  layers: { layer: string; count: number }[];
}

/** The answer of `usages.query`. */
export interface UsagesAnswer {
  snapshot: number;
  symbol: Place;
  signature: string | null;
  doc: string | null;
  path: string;
  depth: number;
  incoming: Walk | null;
  outgoing: Walk | null;
  /** The consumers over a bridge rule; absent in an export of an older version. */
  bridge_incoming?: BridgeWalk | null;
  /** The providers over a bridge rule; absent in an export of an older version. */
  bridge_outgoing?: BridgeWalk | null;
  summary: Summary;
  impact: Impact;
  /** `unavailable` while no indexer exists for the project. */
  level2: string;
  /** Id of the language of the symbol's file (ADR 0072); absent in an export of an older version. */
  language?: string;
  /** The report of the last scan; `null` if no scan stored one, absent in an older export. */
  scan_report?: ScanReport | null;
}

/** The code line of one hit, from `usages.code`. */
export interface CodeLine {
  path: string;
  line: number;
  text: string;
}

/** The answer of `usages.code`. */
export interface CodeAnswer {
  available: boolean;
  lines: CodeLine[];
}
