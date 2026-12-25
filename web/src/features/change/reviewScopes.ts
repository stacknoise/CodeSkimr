import type { ReleaseEntry } from "../scan/types";
import { SCOPE } from "./reviewConsts";
import type { ReviewAnswer } from "./reviewTypes";
import type { Selection } from "./types";

/** What a review can be made of (mock 150): the id says which, `subject` is the name of the release
 * or of the review the base comes from, and `selection` is what `review.create` is asked. */
export interface ScopeChoice {
  id: (typeof SCOPE)[keyof typeof SCOPE];
  subject: string | null;
  selection: Selection;
}

/** The newest snapshot a review looks at: the last of its targets. */
function lastTarget(review: ReviewAnswer): number | undefined {
  return review.targets.length === 0 ? undefined : Math.max(...review.targets);
}

/** The review that was worked on last, if one has a target. */
function lastReview(reviews: readonly ReviewAnswer[]): ReviewAnswer | undefined {
  return [...reviews]
    .filter((review) => lastTarget(review) !== undefined)
    .sort((a, b) => b.updated - a.updated)[0];
}

/** The ways to start a review: everything since the newest release, everything since the last
 * review (each only if it leaves something new, that is, if its base is not the newest snapshot)
 * and the snapshots the screen has picked. The first one is the one to go with. */
export function scopeChoices(input: {
  releases: readonly ReleaseEntry[];
  reviews: readonly ReviewAnswer[];
  newest: number | null;
  picked: Selection;
}): ScopeChoice[] {
  const choices: ScopeChoice[] = [];
  const release = input.releases[0];
  if (release !== undefined && release.snapshot !== input.newest) {
    choices.push({
      id: SCOPE.release,
      subject: release.name,
      selection: { base: release.snapshot, target: null },
    });
  }
  const last = lastReview(input.reviews);
  const base = last === undefined ? undefined : lastTarget(last);
  if (last !== undefined && base !== undefined && base !== input.newest) {
    choices.push({ id: SCOPE.last, subject: last.name, selection: { base, target: null } });
  }
  choices.push({ id: SCOPE.own, subject: null, selection: input.picked });
  return choices;
}
