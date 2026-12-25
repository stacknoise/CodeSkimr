import type { ScanEntry } from "../scan/types";

/** A list of the answer, cut to its limit (`ListedOut` in crates/application/src/compare/wire.rs). */
export interface Listed<T> {
  total: number;
  is_cut: boolean;
  items: T[];
}

/** A symbol of one of the two scans. */
export interface SymbolOut {
  id: number;
  kind: string;
  qualified_name: string;
  signature: string | null;
  visibility: string | null;
  path: string;
}

/** A symbol of both scans: as the base and as the target have it. */
export interface MatchedOut {
  base: SymbolOut;
  target: SymbolOut;
  reasons: string[];
  narrowed: boolean;
  /** Whether the pair was found by name and shape, not by the key (ADR 0225). */
  by_shape?: boolean;
  /** Direct usages of a symbol whose content alone changed (no checklist); absent otherwise. */
  usages?: number | null;
}

/** The symbol that holds a usage. */
export interface HolderOut {
  id: number;
  kind: string;
  qualified_name: string;
}

/** One direct usage of a symbol in the base scan. */
export interface UsageOut {
  from: HolderOut;
  path: string;
  line: number;
  /** How far below the first line of the holder the usage lies, in the older scan. */
  line_in_holder?: number | null;
  column: number;
  kind: string;
  confidence: string;
  /** Whether level 2 verified the usage; absent in an answer of an older version. */
  verified?: boolean;
  status: string;
}

/** A symbol of another language that uses a symbol over a bridge rule (ADR 0126): declared by the
 * project, so it has no line and no confidence. */
export interface BridgedUsageOut {
  from: HolderOut;
  path: string;
  rule: string;
  kind: string;
  contract: string;
  status: string;
}

/** A symbol whose usages the change can break, with those usages. */
export interface SymbolImpactOut {
  symbol: SymbolOut;
  cause: string;
  reasons: string[];
  narrowed: boolean;
  usages: Listed<UsageOut>;
  not_touched: number;
  /** Of those, the probable ones; absent in an answer of an older version. */
  not_touched_probable?: number;
  /** The uses over a bridge rule, apart from `usages`; absent in an answer of an older version. */
  bridged?: Listed<BridgedUsageOut>;
  /** Of those, the ones not touched; absent in an answer of an older version. */
  not_touched_bridged?: number;
}

/** A critical symbol the change touches. */
export interface CriticalOut {
  annotation: number;
  kind: string;
  qualified_name: string;
  outcome: string;
}

/** A dependency between two layers that is new in the target scan. */
export interface LayerEdgeOut {
  from: string;
  to: string;
  count: number;
}

/** The layer rules the target breaks and the base did not. */
export interface LayersOut {
  new_violations: LayerEdgeOut[];
  new_cycles: LayerEdgeOut[];
}

/** The numbers at the head of the answer; the usage counts are `null` without the impact. */
export interface SummaryOut {
  changed_symbols: number;
  public_symbols: number;
  usages_certain: number | null;
  usages_probable: number | null;
  usages_not_touched: number | null;
  usages_not_touched_probable?: number | null;
  /** Uses over a bridge rule, listed apart; `null` without the impact, absent in an older answer. */
  usages_bridged?: number | null;
  usages_not_touched_bridged?: number | null;
}

/** One reason behind a level of attention (ADR 0291). */
export interface RiskReasonOut {
  /** `critical`, `layer_break`, `open_usages`, `many_callers`, `complexity`, `new_finding`,
   * `untested` or `hotspot`. */
  reason: string;
  /** Whether the reason alone makes the symbol high. */
  hard: boolean;
  /** The number behind the reason (usages not adapted, callers); `null` for the others. */
  count: number | null;
}

/** The level of attention of one listed symbol (ADR 0291). */
export interface RiskOut {
  /** The id of the symbol as listed. */
  id: number;
  /** The list it is in: `added`, `removed`, `changed` or `moved`. */
  cause: string;
  /** `high`, `medium` or `routine`. */
  level: string;
  /** Whether the usages were read where they matter; if not, the level may be too low. */
  usages_read: boolean;
  /** The reasons, hard before soft. */
  reasons: readonly RiskReasonOut[];
}

/** The answer of `scans.compare` and `scans.impact` (docs/compare.md, `"schema": 1`). */
export interface ChangeAnswer {
  schema: number;
  project: number;
  base: ScanEntry;
  target: ScanEntry;
  summary: SummaryOut;
  added: Listed<SymbolOut>;
  removed: Listed<SymbolOut>;
  changed: Listed<MatchedOut>;
  moved: Listed<MatchedOut>;
  critical: CriticalOut[];
  layers: LayersOut;
  impact: Listed<SymbolImpactOut> | null;
  /** The level of attention of every listed symbol (ADR 0291); left out by an older server. */
  risk?: readonly RiskOut[];
  /** Whether the reason `new_finding` was checked; `false`: not stored for the base or the target. */
  new_finding_checked?: boolean;
  is_cut: boolean;
  direct_usages_only: boolean;
  /** The names of listed symbols that only an older chosen snapshot has (ADR 0278). */
  in_between?: readonly string[];
  /** For each of them the newest chosen snapshot that has it (a snapshot id); the symbols of the
   * newest target are not named. */
  in_between_from?: Readonly<Record<string, number>>;
}

/** One row of the table of the impact: a symbol the difference removes, changes or adds. */
export interface ImpactRow {
  /** Unique within the answer; names the row for the selection. */
  key: string;
  /** What happened: `removed`, `changed` or `added`. */
  cause: string;
  /** The symbol as the target has it, or as the base has it if it is removed. */
  symbol: SymbolOut;
  /** Why it changed; empty for a removed or new symbol. */
  reasons: string[];
  narrowed: boolean;
  /** The symbol as the base has it, for the old signature. */
  before: SymbolOut | null;
  /** Its usages; `null` if the change cannot break any. */
  impact: SymbolImpactOut | null;
  /** How many direct usages a symbol has whose content alone changed; for information only. */
  contentUsages?: number | null;
}

/** The two ends of a comparison as the screen asks for them, by the `scan` id of the entry; `null` leaves the choice to the
 * registry (the newest scan against the one before). */
export interface Selection {
  base: number | null;
  target: number | null;
  /** More scans that form one target together with `target` (ADR 0278); none for two scans. */
  more?: readonly number[];
}

/** The answer of `scans.impact_markdown`: the text `codeskimr change --markdown` prints. */
export interface MarkdownAnswer {
  markdown: string;
}

/** One metric that moved (`MoveOut` in crates/application/src/compare/metrics_wire.rs). */
export interface MetricMoveOut {
  metric: string;
  from: number;
  to: number;
  direction: string;
  crossing: string | null;
}

/** One object whose metrics moved (`MetricChangeOut`). */
export interface MetricChangeOut {
  name: string;
  kind: string;
  path: string;
  verdict: string;
  crosses: boolean;
  moves: MetricMoveOut[];
}

/** The answer of `scans.metrics` (docs/compare.md, `"schema": 1`). */
export interface MetricsAnswer {
  schema: number;
  project: number;
  base: ScanEntry;
  target: ScanEntry;
  level: string;
  looked_at: number;
  worse: Listed<MetricChangeOut>;
  better: Listed<MetricChangeOut>;
  is_cut: boolean;
}
