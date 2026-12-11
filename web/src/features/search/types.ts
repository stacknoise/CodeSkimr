/** One hit of `search.query` (crates/app/src/ui_commands/search.rs). */
export interface Hit {
  id: number;
  name: string;
  qualified_name: string;
  kind: string;
  path: string;
  parent: number | null;
  /** The project the symbol belongs to; a search over all projects mixes them. */
  project: number;
  project_name: string;
}

/** One file of `search.query`: a file that declares at least one type. */
export interface FileHit {
  path: string;
  loc: number;
  /** The first type of the file, where the explorer opens it. */
  first_type: number;
  project: number;
  project_name: string;
}

/** Where the explorer opens the symbol of a kept explanation. */
export interface AnswerTarget {
  id: number;
  parent: number | null;
  kind: string;
}

/** One kept AI explanation of `search.query` (crates/app/src/ui_commands/search_explanations.rs). */
export interface AnswerHit {
  project: number;
  project_name: string;
  qualified_name: string;
  path: string;
  /** `explanation` or `pseudocode`. */
  output: string;
  language: string;
  /** Plain text; the words found sit between U+0001 and U+0002. */
  snippet: string;
  /** `true` if the symbol changed since the answer, `null` if it could not be read now. */
  outdated: boolean | null;
  /** `null` if the symbol is not in the snapshot now. */
  target: AnswerTarget | null;
}

/** The answer of `search.query`. */
export interface SearchResult {
  snapshot: number | null;
  /** Symbols of the snapshot, which the search runs over. */
  entries: number | null;
  hits: Hit[];
  files: FileHit[];
  /** Only for the filter "Explanations"; absent when there is none. */
  explanations?: AnswerHit[];
}
