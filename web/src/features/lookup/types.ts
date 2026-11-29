import type { KEY_KIND } from "./consts";

/** The scan an answer was read from. */
export interface Snapshot {
  id: number;
  age_seconds: number;
}

/** The note of an answer that was cut: its code and what explains it (`limit`, maybe `total`). */
export interface Notice {
  code: string;
  description: string;
  params: Record<string, string>;
}

/** A constant of the project. */
export interface ConstantHit {
  id: number;
  name: string;
  qualified_name: string;
  path: string;
  signature: string | null;
}

/** A key of a configuration file or of a text file of the translations. */
export interface KeyHit {
  name: string;
  kind: (typeof KEY_KIND)[keyof typeof KEY_KIND];
  path: string;
  line: number;
}

/** The answer of `search.constants` (the MCP tool `find_constants`). */
export interface ConstantsAnswer {
  snapshot: Snapshot;
  constants: ConstantHit[];
  keys: KeyHit[];
  keys_searched: boolean;
  notice: Notice | null;
}

/** A function that resembles the question. */
export interface MatchHit {
  id: number;
  qualified_name: string;
  kind: string;
  path: string;
  line: number;
  end_line: number;
  similarity_percent: number;
}

/** The answer of `search.similar` (the MCP tool `find_similar_code`). */
export interface SimilarAnswer {
  snapshot: Snapshot;
  min_similarity_percent: number;
  matches: MatchHit[];
  notice: Notice | null;
}
