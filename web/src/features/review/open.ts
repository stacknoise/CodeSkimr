import { PART } from "../explain/consts";
import { showPart } from "../explain/explain";
import { adoptReview } from "./review";

/** Selects the tab "AI code review" of the symbol that is shown and shows the review with this id
 * in it (the jump of the message panel, ADR 0257 point 9). */
export function openReviewTab(project: number, review: number): void {
  showPart(PART.review);
  void adoptReview(project, review);
}
