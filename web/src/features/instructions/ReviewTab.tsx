import { createEffect, createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Failure } from "../explorer/failure";
import { Problem } from "./Problem";
import styles from "./Instructions.module.css";
import { ReviewDetail } from "./ReviewDetail";
import { ReviewTable } from "./ReviewTable";
import { ProposalLimits } from "./Limits";
import { reviewAsked, takeRequestedReview } from "./state";
import { openReviews, reviewsAreLoaded, reviewsError } from "./store";

const [chosen, setChosen] = createSignal<string | null>(null);
/** The failure of the last decision; it outlives the new reading of the list that follows it. */
const [failure, setFailure] = createSignal<Failure | null>(null);

/** Forgets the choice (the tests of the screen). */
export function resetReviewChoice(): void {
  setChosen(null);
  setFailure(null);
}

/** Chooses the proposal that another screen asked to see (the bell of the top bar). */
function chooseWhenAsked(): void {
  createEffect(() => {
    if (reviewAsked()) {
      setChosen(takeRequestedReview());
    }
  });
}

/** The page "Proposals": what agents proposed and a person has not decided on yet (mock 57 c), with
 * the note that until then other agents are handed it only as unchecked data. */
export function ReviewTab(props: { project: number }) {
  chooseWhenAsked();
  const current = () => openReviews().find((review) => review.key === chosen());
  return (
    <>
      <Show when={reviewsError()}>{(failed) => <Problem failure={failed()} />}</Show>
      <p class={styles.banner} role="status">
        {t(I18N_KEYS.INSTR_REVIEW_WAITING, { count: openReviews().length })}
        <ProposalLimits />
      </p>
      <Show
        when={openReviews().length > 0}
        fallback={reviewsAreLoaded() ? <p>{t(I18N_KEYS.INSTR_REVIEW_NONE)}</p> : null}
      >
        <>
          <ReviewTable
            rows={openReviews()}
            chosen={chosen()}
            onChoose={(key) => {
              setFailure(null);
              setChosen(key);
            }}
          />
          <Show when={current()} keyed>
            {(review) => (
              <ReviewDetail
                project={props.project}
                review={review}
                failure={failure()}
                onFailed={setFailure}
                onClose={() => setChosen(null)}
              />
            )}
          </Show>
        </>
      </Show>
    </>
  );
}
