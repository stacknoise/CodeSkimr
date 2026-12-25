import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { COPY } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { reviewLevels } from "./review";
import { reviewMarkdown } from "./reviewMarkdown";
import type { ReviewAnswer } from "./reviewTypes";

/** The button "Copy as Markdown" of the review: the name, the progress and the open symbols with
 * their levels, made in the browser from what the tab shows and put on the clipboard. */
export function CopyReview(props: { review: ReviewAnswer }) {
  const { state, copy } = createCopier();
  const label = () =>
    state() === COPY.copied
      ? I18N_KEYS.CHANGE_VIEW_COPY_DONE
      : state() === COPY.failed
        ? I18N_KEYS.CHANGE_VIEW_COPY_FAILED
        : I18N_KEYS.CHANGE_VIEW_COPY;
  return (
    <span role="status">
      <Button onClick={() => copy(reviewMarkdown(props.review, reviewLevels()))}>
        {t(label())}
      </Button>
    </span>
  );
}
