/** One side of a rule as the project file holds it; a list that is empty may be left out. */
export interface SideOut {
  /** In the rules of a main project: the sub project, or `*` for all of them (ADR 0256). */
  project?: string | null;
  language?: string | null;
  paths?: string[];
  symbols?: string[];
}

/** A rule as `bridges.set` takes it. */
export interface RuleInput {
  name: string;
  kind: string;
  contract: string;
  provider: SideOut;
  consumer: SideOut;
  reason?: string | null;
}

/** A symbol at one end of a link. */
export interface LinkedSymbol {
  /** In the answer for a main project: the sub project the symbol lies in. */
  project?: string;
  project_id?: number;
  id: number;
  qualified_name: string;
  kind: string;
  path: string;
}

/** One link: the consumer `from` uses the provider `to`. */
export interface LinkOut {
  from: LinkedSymbol;
  to: LinkedSymbol;
}

/** One rule with what it linked. */
export interface RuleOut extends RuleInput {
  links: number;
  code: string | null;
  sample: LinkOut[];
  /** Sub projects the rule names that have no scan yet (main project only). */
  waiting?: string[];
}

/** A sub project with the snapshot the links of a main project come from. */
export interface SubScan {
  project: number;
  name: string;
  /** The folder in the main project; the sides of a rule name a sub project by it. */
  path: string;
  snapshot: number | null;
  scanned_at: number | null;
}

/** The links of one rule from one sub project into another: an arrow of the diagram. */
export interface Flow {
  rule: string;
  kind: string;
  consumer: number;
  provider: number;
  count: number;
}

/** The answer of `bridges.show` and `bridges.preview`. */
export interface BridgesOut {
  /** Whether the project has a scan; left out in the answer for a main project. */
  scanned?: boolean;
  /** `true` in the answer for a main project: the links reach across its sub projects. */
  main?: boolean;
  subs?: SubScan[];
  /** The newest scans of the named sub projects lie further apart than `projects.stale_hint`. */
  stale?: boolean;
  /** The sub project to scan again, when `stale`. */
  oldest?: string | null;
  /** The code of the failure that kept the links of a main project from being worked out
   * (`CFG-114`); the rules are then listed without links and can be corrected. */
  invalid?: string;
  /** The version of the project file as it was read; sent back with a change (CFG-106). */
  file_version?: string;
  max_links: number;
  rules: RuleOut[];
  /** The arrows of the diagram of a main project. */
  flows?: Flow[];
}

/** The input of `bridges.set` and `bridges.preview`. */
export interface BridgesInput {
  project: number;
  max_links: number;
  rules: RuleInput[];
  file_version?: string;
}

/** An interface file that was read for suggestions. */
export interface SuggestedFile {
  path: string;
  operations: number;
  skipped: number;
}

/** A draft of a rule and the file it comes from. */
export interface SuggestedRule extends RuleInput {
  source: string;
}

/** The answer of `bridges.suggest`. */
export interface SuggestOut {
  files: SuggestedFile[];
  suggestions: SuggestedRule[];
  already: number;
  truncated: boolean;
  search_cut: boolean;
  /** Files left out because they are too big or nested too deep. */
  left_out: number;
}
