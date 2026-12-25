import type { ASSESSMENTS, KINDS, ORDERS, TAB, UNUSED_FILTERS } from "./consts";

/** A view of the screen. */
export type Tab = (typeof TAB)[keyof typeof TAB];
/** A ranking: every tab but the overview. */
export type RankingName = Exclude<
  Tab,
  "overview" | "hotspots" | "code_map" | "change_coupling" | "knowledge"
>;
/** The kinds of symbols a ranking holds. */
export type Kinds = (typeof KINDS)[number]["id"];
/** Which count the most used symbols are sorted by. */
export type Order = (typeof ORDERS)[number]["id"];
/** How much "no usage found" says about a symbol. */
export type Assessment = (typeof ASSESSMENTS)[number]["id"];

/** A choice of the filter of the unused symbols. */
export type UnusedFilter = (typeof UNUSED_FILTERS)[number]["id"];

/** One symbol of a ranking (`RowOut` of crates/app/src/ui_commands/stats.rs). */
export interface Row {
  id: number;
  name: string;
  qualified_name: string;
  kind: string;
  path: string;
  language: string;
  parent: number | null;
  visibility: string | null;
  test: boolean;
  certain: number;
  total: number;
  complexity: number | null;
  complexity_rating: string | null;
  loc: number | null;
  efferent: number | null;
  afferent: number | null;
  assessment: Assessment | null;
  /** Why the row is judged so, for a symbol without usages (ADR 0101). */
  reason: Reason | null;
}

/** The reasons of a symbol without usages. */
export type Reason = "private" | "internal" | "public" | "approximate" | "tested_only";

/** The symbols without usages per assessment. */
export interface UnusedCounts {
  likely: number;
  public: number;
  approximate: number;
  tests_hidden: number;
  left_out: number;
}

/** An entry of the exception list in `.codeskimr.toml` (ADR 0101). */
export interface IgnoreRule {
  paths?: string[];
  symbols?: string[];
  reason: string;
}

/** A symbol without usages that an entry of the exception list covers. */
export interface LeftOut {
  row: Row;
  rule: IgnoreRule;
}

/** The answer of `stats.ranking`. */
export interface RankingAnswer {
  snapshot: number | null;
  rows: Row[];
  total: number;
  unused: UnusedCounts | null;
  left_out: LeftOut[];
}

/** One bar of the complexity histogram. */
export interface Bar {
  complexity: number;
  count: number;
}

/** A class of complexities (`from` to `to`, open upwards when `to` is null) with its functions. */
export interface ClassBar {
  from: number;
  to: number | null;
  count: number;
  over: boolean;
  label: string;
}

/** The answer of `stats.overview`. */
export interface Overview {
  snapshot: number | null;
  files: number;
  symbols: number;
  ranked: number;
  references: { certain: number; probable: number };
  unused: UnusedCounts;
  complexity: { limit: number; over_limit: number; histogram: Bar[] };
  top: { most_used: Row[]; unused: Row[]; complexity: Row[]; coupling: Row[] };
}

/** The trend of a file against the start of the window. */
export type HotTrend = "worse" | "better" | "same";

/** One file of the hotspot view (`HotspotOut` of crates/app/src/ui_commands/hotspots.rs). */
export interface HotFile {
  path: string;
  changes: number;
  complexity: number;
  complexity_before: number | null;
  trend: HotTrend | null;
  loc: number;
  first_type: number | null;
  hot: boolean;
  rank: number;
}

/** Where the numbers of the hotspots come from. */
export type HotSource = "git" | "scan";

/** The answer of `git_history.hotspots` (crates/screens/src/git_history_hotspots.rs). */
export interface GitHotspotsAnswer {
  enabled: boolean;
  months: number;
  commit_limit: number;
  complexity_limit: number;
  files: {
    path: string;
    commits: number;
    complexity: number;
    loc: number;
    first_type: number | null;
    hot: boolean;
    rank: number;
  }[];
  total: number;
  hot: number;
}

/** The answer of `stats.hotspots`. */
export interface HotspotsAnswer {
  scans: number;
  enough: boolean;
  min_scans: number;
  change_limit: number;
  complexity_limit: number;
  files: HotFile[];
  total: number;
  hot: number;
}

/** The hotspots as the screen shows them, from either source. From Git `scans` is the number of
 * months, `change_limit` the number of commits and a file has no trend. */
export interface ShownHotspots extends HotspotsAnswer {
  source: HotSource;
}

/** One scan in the series of a file. */
export interface SeriesPoint {
  created: number;
  complexity: number | null;
  changed: boolean;
}

/** The answer of `stats.hotspot_series`. */
export interface SeriesAnswer {
  points: SeriesPoint[];
}

/** How the hotspots are shown. */
export type HotView = "map" | "table";

/** One file of the code map (`MapFileOut` of crates/app/src/ui_commands/code_map.rs). */
export interface MapFile {
  path: string;
  group: string;
  language: string;
  loc: number;
  complexity: number;
  first_type: number | null;
}

/** The answer of `stats.code_map`. */
export interface CodeMapAnswer {
  snapshot: number | null;
  files: MapFile[];
  total: number;
  others_loc: number;
  complexity_limit: number;
}

/** One shared scan of a pair. */
export interface SharedScan {
  created: number;
  changed: number;
}

/** One pair of the change coupling (`CoupledPairOut` of crates/app/src/ui_commands). */
export interface CoupledPair {
  a: string;
  b: string;
  shared: number;
  changes_a: number;
  changes_b: number;
  coupling: number;
  hidden: boolean;
  last: number;
  recent: SharedScan[];
  type_a: number | null;
  type_b: number | null;
}

/** The answer of `git_history.coupling`; `shared` counts commits. */
export interface GitCouplingAnswer {
  enabled: boolean;
  months: number;
  commits: number;
  skipped: number;
  truncated: boolean;
  total: number;
  hidden: number;
  pairs: CoupledPair[];
}

/** The answer of `stats.change_coupling`. */
export interface CouplingAnswer {
  scans: number;
  skipped: number;
  total: number;
  hidden: number;
  pairs: CoupledPair[];
}

/** The coupling as the screen shows it, from either source. From Git `scans` counts commits. */
export interface ShownCoupling extends CouplingAnswer {
  source: HotSource;
}

/** One person who holds lines of a module; the name as the project shows authors in the screen. */
export interface KnowledgePerson {
  who: string | null;
  share: number;
}

/** One module of the knowledge distribution. */
export interface KnowledgeModule {
  name: string;
  lines: number;
  files: number;
  files_left_out: number;
  nobody: number;
  bus_factor: number | null;
  hint: "only_one" | "tight" | "history_too_short" | null;
  persons: KnowledgePerson[];
  others: number;
}

/** What `git_history.knowledge` answers. */
export interface KnowledgeAnswer {
  enabled: boolean;
  state: "none" | "ready";
  old: boolean;
  computed: number | null;
  partial: boolean;
  files_left_out: number;
  depth_months: number | null;
  modules: KnowledgeModule[];
}
