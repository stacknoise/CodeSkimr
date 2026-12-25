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
  progress: ReviewProgress;
  compared_with: number | null;
  items: ReviewItem[];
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
