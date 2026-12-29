import type { EVENT, STAGES, STATE, STOP } from "./consts";

/** A stage name. */
export type Stage = (typeof STAGES)[number];

/** One event of the stream. */
export type WireEvent =
  | {
      type: typeof EVENT.progressed;
      project: number;
      stage: Stage;
      done: number;
      total: number;
      /** Milliseconds since the stage started, as the server measured them. */
      elapsed_ms?: number;
      /** Label of the step of writing the snapshot, while the stage `persist` is in one. */
      step?: string;
      /** Place of that step in the write, counted from one. */
      step_number?: number;
      /** How many steps a write has at most. */
      steps?: number;
    }
  | {
      type: typeof EVENT.created;
      project: number;
      snapshot: number;
      /** Milliseconds that loading language packs took; the scan time leaves them out. */
      pack_load_ms?: number;
      /** Whether the scan found no file changed and only confirmed the snapshot (ADR 0093). */
      unchanged?: boolean;
      /** Whether the snapshot is a base scan, kept apart from the history (ADR 0305). */
      base?: boolean;
    }
  | { type: typeof EVENT.changed; project: number; files: number; rescan: boolean }
  | {
      type: typeof EVENT.stopped;
      project: number;
      reason: (typeof STOP)[keyof typeof STOP];
      code: string | null;
    };

/** The step of writing the snapshot that the stage `persist` reported last. */
export interface StepRun {
  name: string;
  number: number;
  of: number;
  /** When the step began, in milliseconds of the clock of the browser. */
  startedAt: number;
}

/** What one stage of a run has reported. Times are in milliseconds of the clock of the browser. */
export interface StageRun {
  done: number;
  total: number;
  startedAt: number;
  endedAt: number | null;
  /** What the server measured for the stage; `null` while it has told nothing. */
  tookMs: number | null;
  /** The step of the write the stage is in; `null` outside a step. */
  step: StepRun | null;
}

/** How a run stands. */
export type RunState = (typeof STATE)[keyof typeof STATE];

/** One scan of one project, as far as the stream told. */
export interface Run {
  project: number;
  startedAt: number;
  endedAt: number | null;
  state: RunState;
  /** The registered code of a failure. */
  code: string | null;
  stages: Partial<Record<Stage, StageRun>>;
  /** Milliseconds the server spent loading language packs during the run (ADR 0059). */
  packLoadMs: number;
  /** Whether the run ended without a change: the server confirmed the snapshot it had. */
  unchanged: boolean;
}

/** The measurements of the budgets that `status.info` returns. */
export type BudgetTargets = Record<
  | "cold_start"
  | "search_keystroke"
  | "explorer_switch"
  | "usages_query"
  | "graph_layout"
  | "full_scan_100k_loc"
  | "incremental_rescan",
  number
>;

/** One scan of the list of the last scans (`scans.list`, ADR 0097). */
export interface ScanEntry {
  /** The snapshot the scan wrote, or confirmed if it found nothing changed; scans without a change
   * share the snapshot of the scan before them. */
  snapshot: number;
  /** Identifies the scan itself; unlike `snapshot` it is unique in the list. */
  scan: number;
  /** Seconds since the Unix epoch. */
  created: number;
  commit: string | null;
  mode: "full" | "incremental";
  files: number;
  symbols: number;
  /** Milliseconds; `null` for a scan stored before the duration was kept. */
  duration_ms: number | null;
  /** Files the scan changed against the one before; `null` for the first scan and for old ones. */
  files_changed: number | null;
  /** The version of the program that made the scan; `null` for a scan stored before it was kept. */
  program_version: string | null;
  /** The channel that started the scan (`terminal`, `browser`, `watch` or `mcp`); `null` for a scan
   * stored before it was kept. */
  origin: string | null;
  /** How long each step of writing the snapshot took, in the order of the write; empty for a scan
   * that wrote nothing and for one stored before the times were kept. */
  steps: StepTime[];
  /** Whether the scan wrote its snapshot (`true`) or confirmed it; the server knows it also when
   * the scan that wrote the snapshot is not in the list. */
  wrote: boolean;
}

/** The time one step of writing a snapshot took. */
export interface StepTime {
  /** Label of the step (`PersistStep` in crates/application). */
  step: string;
  duration_ms: number;
}

/** The output of `scans.list`. */
export interface ScanHistoryAnswer {
  scans: ScanEntry[];
  /** How many of the newest scans the log keeps (ADR 0155). */
  recent: number;
  /** Average duration in milliseconds of the scans that have one. */
  average_ms: number | null;
}

/** The first symbol of a file with syntax errors, as the explorer opens it. */
export interface FirstSymbol {
  /** Id of the symbol in the newest scan. */
  id: number;
  name: string;
  kind: string;
}

/** One syntax problem of a file; line and column count from one. */
export interface SyntaxProblem {
  /** Text the grammar does not fit (`unexpected`) or a token it expects and the file lacks. */
  kind: "unexpected" | "missing";
  line: number;
  column: number;
  /** The token that is expected, or the start of the unexpected text. */
  detail: string;
  /** The line of the file that holds the problem. */
  snippet: string;
}

/** A file of the newest scan that the parser read with syntax errors (`scans.syntax_errors`). */
export interface SyntaxErrorFile {
  path: string;
  language: string;
  loc: number;
  /** Whether the file lies in a test folder, a fixture that is broken on purpose, for one. */
  test: boolean;
  /** `null` if the parser found no symbol in the file. */
  symbol: FirstSymbol | null;
  /** The first problems of the file in its order; empty for a scan from before they were stored. */
  problems: SyntaxProblem[];
}

/** The answer of `scans.syntax_errors`. */
export interface SyntaxErrorsAnswer {
  files: SyntaxErrorFile[];
}

/** One place that matches several symbols (`scans.ambiguous_places`). */
export interface AmbiguousPlace {
  path: string;
  /** One-based. */
  line: number;
  column: number;
  /** The symbol that holds the place. */
  from: AmbiguousSymbol;
  /** The symbols it could mean. */
  candidates: AmbiguousSymbol[];
}

/** A symbol of the list, with what a jump to the explorer needs (`id` 0: not in the snapshot). */
export interface AmbiguousSymbol {
  id: number;
  qualified_name: string;
  kind: string;
}

/** The answer of `scans.ambiguous_places`. */
export interface AmbiguousAnswer {
  /** All places, also those the list leaves out. */
  total: number;
  /** How many of them are in tests, test data and examples. */
  examples: number;
  places: AmbiguousPlace[];
}

/** The answer of `retention.get` and `retention.set_recent` (ADR 0155). */
export interface RetentionAnswer {
  project: number;
  /** The number of last scans the log keeps (ADR 0155). */
  recent: number;
  /** Whether the project chose the number of last scans, not the default. */
  recent_own: boolean;
  /** `scans.recent_count`. */
  recent_default: number;
  /** The most a project may be set to list as last scans. */
  recent_max: number;
  /** `snapshots.warn_size_mb`: the size of the file in megabytes above which the tab warns. */
  warn_size_mb: number;
}

/** The share of one language in a snapshot (`snapshots.list`). */
export interface SnapshotLanguage {
  language: string;
  files: number;
  loc: number;
  symbols: number;
}

/** One kept snapshot with the scan that wrote it and the scans that confirmed it (ADR 0155). */
export interface SnapshotEntry {
  snapshot: number;
  /** The scan that wrote the snapshot; the comparison names a snapshot by it. */
  scan: number;
  /** Seconds since the Unix epoch, when that scan ended. */
  created: number;
  commit: string | null;
  /** The branch of that scan; `null` for a source without Git, a detached `HEAD` and old scans. */
  branch: string | null;
  /** A tag that points at the commit; `null` if there is none. */
  tag: string | null;
  /** Whether a base scan wrote it (ADR 0305); the server leaves the field out otherwise. */
  base?: boolean;
  mode: "full" | "incremental";
  files: number;
  symbols: number;
  /** `null` for the first snapshot and for one written before this was stored. */
  files_changed: number | null;
  /** Milliseconds; `null` for a snapshot written before the time was stored. */
  duration_ms: number | null;
  program_version: string | null;
  /** How many scans of the scan log found nothing changed and confirmed the snapshot. */
  confirmed: number;
  /** Seconds since the epoch of the newest of those scans; `null` if no scan confirmed it. */
  last_confirmed: number | null;
  /** The ids of the scans that wrote or confirmed it, newest first. */
  scans: number[];
  steps: StepTime[];
  languages: SnapshotLanguage[];
}

/** The output of `snapshots.resolve_base`: the snapshot of the scan that read a tag, commit or
 * branch (ADR 0263). */
export interface BaseAnswer {
  schema: number;
  snapshot: number;
  scan: number;
  created: number;
  commit: string | null;
  branch: string | null;
  tag: string | null;
}

/** The output of `snapshots.list`: the kept snapshots, newest first. */
export interface SnapshotListAnswer {
  schema: number;
  snapshots: SnapshotEntry[];
}

/** One release: a snapshot with a name (ADR 0290). */
export interface ReleaseEntry {
  snapshot: number;
  name: string;
  note: string | null;
  /** Seconds since the Unix epoch, when the scan that wrote the snapshot ended. */
  created: number;
  commit: string | null;
  mode: "full" | "incremental";
  files: number;
  symbols: number;
}

/** The output of `releases.list`: the releases, newest first. */
export interface ReleaseListAnswer {
  schema: number;
  releases: ReleaseEntry[];
}

/** The output of `releases.suggest_name`: the tag Git suggests, `null` without one. */
export interface ReleaseSuggestion {
  name: string | null;
}
