import type { SourceToken } from "../explorer/types";

/** One measured value of a side. */
export interface Figure {
  kind: string;
  value: number;
  rating: string | null;
}

/** One side of the answer of `symbols.compare`. */
export interface CompareSide {
  symbol: number | null;
  name: string | null;
  kind: string | null;
  path: string;
  language: string | null;
  first_line: number;
  last_line: number;
  lines: string[];
  tokens: SourceToken[];
  metrics: Figure[];
  /** True when the file changed since the scan; left out when that cannot be told. */
  stale?: boolean | null;
}

/** One row of the side-by-side view: indices into the lines of both sides. */
export interface CompareRow {
  kind: "equal" | "removed" | "added" | "changed";
  left: number | null;
  right: number | null;
}

/** The answer of `symbols.compare`. */
export interface CompareAnswer {
  left: CompareSide;
  right: CompareSide;
  similarity_percent: number | null;
  rows: CompareRow[];
  rows_skipped: boolean;
  removed: number;
  added: number;
  changed: number;
}

/** A side as the command takes it: a symbol of the newest scan, or the lines of a file. */
export type SideRef = { symbol: number } | { path: string; first_line: number; last_line: number };
