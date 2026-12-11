/** The figures the drift follows; the names of the answer of `stats.drift` (ADR 0219). */
export type Figure =
  "layer_violations_new" | "layer_violations_old" | "module_cycles" | "coupling_ce";

/** How the points are put together. */
export type Grouping = "scan" | "day" | "week";

/** The verdict on one figure; less is better for all of them. */
export type Verdict = "better" | "worse" | "same" | "unknown";

/** One point of a series: the time in seconds and the value, `null` for a scan without a figure. */
export interface SeriesPoint {
  at: number;
  value: number | null;
}

export interface Series {
  figure: Figure;
  points: SeriesPoint[];
}

/** A mark on the time line: a new program version or changed layers, rules or baseline. */
export interface Marker {
  at: number;
  kind: "program_version" | "rules_changed";
  program_version: string | null;
}

/** A row of the table: the figure now, 30 days ago and 6 months ago, and the verdict. */
export interface Row {
  figure: Figure;
  now: number | null;
  days_30: number | null;
  days_180: number | null;
  verdict: Verdict;
}

/** The answer of `stats.drift`. */
export interface DriftReport {
  schema: number;
  grouping: Grouping;
  scans: number;
  first_at: number | null;
  series: Series[];
  markers: Marker[];
  rows: Row[];
}

/** Which markers the charts show. */
export type MarkerChoice = "all" | "version" | "rules" | "none";
