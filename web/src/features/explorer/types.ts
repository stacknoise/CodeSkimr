/** A type in the tree (crates/app/src/ui_commands/explorer.rs). */
export interface TypeNode {
  id: number;
  name: string;
  /** The qualified name, which an annotation names its symbol by (ADR 0068). */
  qualified_name: string;
  kind: string;
  members: number;
  /** Id of the language pack of the declaring file. */
  language: string;
  /** What the qualified names of the symbols inside a module start with, if that is not its own
   * qualified name (the module keeps the path of its file, ADR 0052). */
  member_scope?: string;
  /** A type that the last scan removed: it stays in its place, dimmed, until the user's next
   * action (ADR 0275). Never sent by the server. */
  removed?: boolean;
}

/** A namespace with its types. */
export interface NamespaceNode {
  name: string;
  types: TypeNode[];
  /** The file module that has this very name, so the row of the namespace opens it; `null` if
   * no file is the namespace. */
  module?: TypeNode | null;
  /** Other symbols that hold functions and constants of the namespace. */
  holders?: TypeNode[];
  /** The name is the path of a file, not a namespace: one row, titled by the file. */
  file?: boolean;
  /** The description of a package (abapGit `package.devc.xml`), if it has one. */
  description?: string;
}

/** A layer with its namespaces; the name is empty for types that belong to no layer. */
export interface LayerNode {
  name: string;
  namespaces: NamespaceNode[];
}

/** The limits behind the colours of the metrics. */
export interface Thresholds {
  complexity_good_max: number;
  complexity_medium_max: number;
  maintainability_good_min: number;
  maintainability_medium_min: number;
  instability_stable_max: number;
  instability_medium_max: number;
}

/** The answer of `explorer.outline`. */
export interface Outline {
  snapshot: number | null;
  layers: LayerNode[];
  thresholds: Thresholds;
}

/** A symbol in the breadcrumb. */
export interface Crumb {
  id: number;
  name: string;
  kind: string;
}

/** One measured value with its rating. */
export interface MetricRow {
  kind: string;
  value: number;
  rating: string | null;
}

/** One row of the member table. */
export interface MemberRow {
  id: number;
  name: string;
  /** The qualified name, which an annotation names its symbol by (ADR 0068). */
  qualified_name: string;
  kind: string;
  visibility: string | null;
  signature: string | null;
  /** The parameters as written when the type has an overload of the member, else empty. */
  parameters: string[];
  complexity: number | null;
  complexity_rating: string | null;
  usages: number;
  first_line: number;
  last_line: number;
}

/** The answer of `explorer.symbol`. */
export interface SymbolInfo {
  snapshot: number;
  id: number;
  name: string;
  qualified_name: string;
  kind: string;
  visibility: string | null;
  is_static: boolean;
  path: string;
  /** Id of the language pack of the declaring file. */
  language: string;
  first_line: number;
  last_line: number;
  signature: string | null;
  doc: string | null;
  /** The layer of the project that owns the symbol; `null` if none does. */
  layer: string | null;
  breadcrumb: Crumb[];
  /** The module (namespace) the symbol sits in, left out if it has none. */
  module?: string;
  metrics: MetricRow[];
  members: MemberRow[];
}

/** A place in the code where a symbol is named. */
export interface SourceSpan {
  /** Index of the line within `lines`, counted from 0. */
  line: number;
  /** First character of the name in the line, counted from 0. */
  start: number;
  /** Position right after its last character. */
  end: number;
  /** The symbol that is named there. */
  symbol: number;
}

/** What a coloured run of code is (crates/application/src/ports/highlight.rs). */
export type TokenClass =
  "comment" | "string" | "number" | "keyword" | "type" | "function" | "attribute";

/** A run of code that has a colour. */
export interface SourceToken {
  /** Index of the line within `lines`, counted from 0. */
  line: number;
  /** First character of the run in the line, counted from 0. */
  start: number;
  /** Position right after its last character. */
  end: number;
  /** What the run is. */
  class: TokenClass;
}

/** The output of `explorer.source`: the declaration of one symbol as it is in the project folder. */
export interface SourceInfo {
  path: string;
  /** First line of the declaration, counted from 1. */
  first_line: number;
  last_line: number;
  /** False for a project that is not a folder on this machine. */
  available: boolean;
  lines: string[];
  /** Whether the declaration is longer than `lines`. */
  truncated: boolean;
  /** Where a symbol is named, in the order of the text; left out where none is known. */
  spans?: SourceSpan[];
  /** The runs that have a colour, in the order of the text; left out for a language without one. */
  tokens?: SourceToken[];
  /** True when the highlighter ran out of time, so that the code is plain (#1386). */
  colours_gave_up?: boolean;
  /** True when the file changed since the scan, so that lines and marks may not fit (ADR 0214). */
  stale?: boolean | null;
  /** True in the HTML export, which never holds source text. */
  excluded?: boolean;
}
