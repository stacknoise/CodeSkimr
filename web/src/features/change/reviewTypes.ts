import type { RiskReasonOut } from "./types";

/** An item of a review, as `review.get` answers it (ADR 0291). */
export interface ReviewItem {
  item: string;
  kind: string | null;
  name: string;
  parameters: string[];
  state: string;
  freshness: string;
  checked_at: number | null;
  note: string | null;
  /** The objection to the item (ADR 0315); only `review.get` and `work.review` fill it. */
  objection?: Objection | null;
  /** A checked item whose callee changed since the check (ADR 0315); `work.review` and `review.get`. */
  environment_changed?: boolean;
}

/** The objection to an item of a review. `reason` is text of the person. */
export interface Objection {
  /** `wrong`, `unwanted`, `missing_test`, `unclear` or `other`. */
  kind: string;
  reason: string;
  /** Whether the symbol or file changed since the person objected. */
  improved: boolean;
}

/** How far a review is. */
export interface ReviewProgress {
  total: number;
  checked: number;
  later: number;
  changed_again: number;
}

/** A review with its progress and, for `review.get` and `review.create`, its items. */
export interface ReviewAnswer {
  id: number;
  name: string;
  base: number;
  targets: number[];
  created: number;
  updated: number;
  /** The work the review belongs to and follows (ADR 0315). */
  work?: { id: number; follows: boolean } | null;
  progress: ReviewProgress;
  compared_with: number | null;
  items: ReviewItem[];
}

/** The level of attention of one symbol of a review, as `review.levels` answers it. */
export interface ReviewLevel {
  kind: string;
  name: string;
  parameters: string[];
  /** `high`, `medium` or `routine`. */
  level: string;
  /** Whether the usages were read where they matter; if not, the level may be too low. */
  usages_read: boolean;
  /** The reasons, hard before soft. */
  reasons: readonly RiskReasonOut[];
}

/** The answer of `review.levels`. */
export interface ReviewLevelsAnswer {
  review: number;
  levels: ReviewLevel[];
}

/** The answer of `review.list`: the reviews of a project with their progress, without items. */
export interface ReviewListAnswer {
  reviews: ReviewAnswer[];
}

/** The answer of `review.set_state`. */
export interface ReviewDone {
  review: number;
  item: ReviewItem | null;
}

/** Where one side of the code of an item stands, as `review.code_diff` answers it. */
export interface CodeSide {
  path: string;
  first_line: number;
  truncated: boolean;
}

/** One row of the difference: the line of each side, `null` where a side has none. */
export interface CodeRow {
  /** `equal`, `removed`, `added` or `changed`. */
  kind: string;
  old: string | null;
  new: string | null;
}

/** The answer of `review.code_diff`. */
export interface CodeAnswer {
  available: boolean;
  /** Why not: `not_git`, `no_commit` or `no_code`. */
  reason: string | null;
  old: CodeSide | null;
  new: CodeSide | null;
  rows: CodeRow[];
}
