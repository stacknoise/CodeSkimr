import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { PERCENT } from "./consts";
import { reviewBusy, reviewList, showReview } from "./review";
import { donePercent, standOf } from "./reviewRows";
import type { MessageKey } from "../../shared/i18n/i18n";
import { REVIEW_STAND } from "./reviewConsts";
import type { ReviewAnswer } from "./reviewTypes";
import parts from "./Parts.module.css";
import styles from "./ReviewTab.module.css";

/** The words for how far a review is. */
function standText(review: ReviewAnswer): string {
  const stand = standOf(review.progress);
  const words: Record<string, MessageKey> = {
    [REVIEW_STAND.again]: I18N_KEYS.CHANGE_REVIEW_MINE_AGAIN,
    [REVIEW_STAND.done]: I18N_KEYS.CHANGE_REVIEW_MINE_DONE,
    [REVIEW_STAND.open]: I18N_KEYS.CHANGE_REVIEW_MINE_OPEN,
  };
  return t(words[stand] ?? I18N_KEYS.CHANGE_REVIEW_MINE_OPEN, {
    count: review.progress.changed_again,
  });
}

/** One review: its name (a click shows it), its size in items, its progress as a bar and its state. */
function MineRow(props: { project: number; review: ReviewAnswer }) {
  return (
    <tr>
      <td>
        <BareButton
          disabled={reviewBusy()}
          onClick={() => void showReview(props.project, props.review.id)}
        >
          {props.review.name}
        </BareButton>
      </td>
      <td>{props.review.progress.total}</td>
      <td>
        <progress
          value={donePercent(props.review.progress)}
          max={PERCENT}
          aria-label={t(I18N_KEYS.CHANGE_REVIEW_MINE_PROGRESS, { name: props.review.name })}
        />
      </td>
      <td>{standText(props.review)}</td>
    </tr>
  );
}

/** The table "My reviews" (mock 150): every review of the project with its size, progress and state. */
export function MyReviews(props: { project: number }) {
  return (
    <Show when={(reviewList() ?? []).length > 0}>
      <section class={styles.mine}>
        <h3>{t(I18N_KEYS.CHANGE_REVIEW_MINE_TITLE)}</h3>
        {/* table-plain: the reviews keep the order they come in, newest first */}
        <table class={parts.table} aria-label={t(I18N_KEYS.CHANGE_REVIEW_MINE_TITLE)}>
          <thead>
            <tr>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_MINE_NAME)}</th>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_MINE_SIZE)}</th>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_MINE_PROGRESS_HEAD)}</th>
              <th>{t(I18N_KEYS.CHANGE_REVIEW_MINE_STAND)}</th>
            </tr>
          </thead>
          <tbody>
            <For each={reviewList() ?? []}>
              {(review) => <MineRow project={props.project} review={review} />}
            </For>
          </tbody>
        </table>
      </section>
    </Show>
  );
}
