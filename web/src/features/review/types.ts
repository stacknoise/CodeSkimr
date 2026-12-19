import type { ReviewFocus, ReviewState, Severity } from "./consts";

/** A line of the text that is sent, counted from 1 in the file. */
export interface CodeLine {
  line: number;
  text: string;
}

/** One file of a module or a namespace in the preview (ADR 0257 point 3). */
export interface ReviewFile {
  id: number;
  /** The path relative to the project root, as the header line of the file will say. */
  path: string;
  lines: number;
  chars: number;
  status: "included" | "generated" | "left_out";
  /** Why a file is left out: its `name` or its `content`; never the finding itself. */
  reason: "name" | "content" | "unreadable" | null;
  selected: boolean;
}

/** The answer of `symbols.review_ai_preview`: what would be sent (nothing is sent by it). */
export interface ReviewPreview {
  symbol: number;
  name: string;
  kind: string;
  language: string;
  provider: string;
  model: string;
  lines: number;
  chars: number;
  tokens_estimate: number;
  max_chars: number;
  /** `clean` if no key was found in the text that is sent. */
  key_check: string;
  /** The instruction to the AI, as it is sent. */
  instruction: string;
  code: CodeLine[];
  /** Hash of what would be sent; the start names it (ADR 0257 point 5). */
  digest: string;
  /** The id of a review of this symbol that runs now, or `null`. */
  running_id?: number | null;
  /** `true` for a module or a namespace: the files below are what is sent. */
  unit?: boolean;
  files?: ReviewFile[];
  /** How many files the confirmation has to name; `null` for a single symbol. */
  confirm_needed_files?: number | null;
}

/** One finding of a review (ADR 0257 point 6). The lines and the file are what the AI named; a
 * finding whose lines lie outside the sent text has no link. */
export interface Finding {
  severity: Severity;
  title: string;
  text: string;
  file: string | null;
  first_line: number | null;
  last_line: number | null;
}

/** One file of a unit as the result shows it: the lines that were sent. */
export interface SentFile {
  id: number;
  /** The path relative to the project root; a finding names its file by this path. */
  path: string;
  code: CodeLine[];
}

/** The answer of `symbols.review_ai_get`. */
export interface ReviewResult {
  id: number;
  symbol: number;
  state: ReviewState;
  started_ms: number;
  finished_ms: number | null;
  provider: string;
  model: string;
  tokens: number | null;
  /** The text that was sent, as the result shows it next to the findings. */
  code: CodeLine[];
  /** The files of a unit that were sent; empty for a symbol with a text of its own. */
  files?: SentFile[];
  findings: Finding[];
}

/** What a start sends along (`symbols.review_ai_start`). */
export interface ReviewRequest {
  project: number;
  symbol: number;
  focus: ReviewFocus;
}
