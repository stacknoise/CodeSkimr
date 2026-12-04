/** One side of a rule as the project file holds it; a list that is empty may be left out. */
export interface SideOut {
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
}

/** The answer of `bridges.show` and `bridges.preview`. */
export interface BridgesOut {
  scanned: boolean;
  /** The version of the project file as it was read; sent back with a change (CFG-106). */
  file_version?: string;
  max_links: number;
  rules: RuleOut[];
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
