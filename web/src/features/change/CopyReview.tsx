import { t } from "../../shared/i18n/i18n";
import { Button } from "../../shared/ui/Button";
import { createCopier } from "../../shared/ui/copier";
import { copyLabelKey } from "./copyLabel";
import { reviewLevels } from "./review";
import { reviewMarkdown } from "./reviewMarkdown";
import type { ReviewAnswer } from "./reviewTypes";

/** The button "Copy as Markdown" of the review: the name, the progress and the open symbols with
 * their levels, made in the browser from what the tab shows and put on the clipboard. */
export function CopyReview(props: { review: ReviewAnswer }) {
  const { state, copy } = createCopier();
  return (
    <span role="status">
      <Button onClick={() => copy(reviewMarkdown(props.review, reviewLevels()))}>
        {t(copyLabelKey(state()))}
      </Button>
    </span>
  );
}
