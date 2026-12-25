import { createMemo, createSignal } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton, PrimaryButton } from "../../shared/ui/Button";
import { changePicked, changeReleases, newestSnapshot } from "./change";
import { changeReviewScope, reviewBusy, reviewList } from "./review";
import { type ScopeChoice, scopeChoices } from "./reviewScopes";
import { ScopeChoices } from "./ScopeChoices";
import type { ReviewAnswer } from "./reviewTypes";
import styles from "./ReviewTab.module.css";

/** The panel "Change scope" of a review (mock 150): the same ways as when starting one, without a
 * name. The ticks of the review stay; what the new scope adds comes in open. The review itself is
 * not offered as the review to go on from. */
export function ChangeScope(props: { project: number; review: ReviewAnswer; onDone: () => void }) {
  const choices = createMemo(() =>
    scopeChoices({
      releases: changeReleases(),
      reviews: (reviewList() ?? []).filter((each) => each.id !== props.review.id),
      newest: newestSnapshot(),
      picked: changePicked(),
    }),
  );
  const [chosen, setChosen] = createSignal<ScopeChoice["id"] | null>(null);
  const current = () => choices().find((each) => each.id === chosen()) ?? choices()[0];
  const apply = () => {
    const choice = current();
    if (choice !== undefined) {
      void changeReviewScope(props.project, props.review.id, choice.selection).then((changed) => {
        if (changed) {
          props.onDone();
        }
      });
    }
  };
  return (
    <fieldset class={styles.scope}>
      <legend class={styles.scopeTitle}>{t(I18N_KEYS.CHANGE_REVIEW_SCOPE_CHANGE_TITLE)}</legend>
      <p class={styles.scopeNote}>{t(I18N_KEYS.CHANGE_REVIEW_SCOPE_CHANGE_NOTE)}</p>
      <ScopeChoices choices={choices()} current={current()} onPick={setChosen} />
      <div class={styles.start}>
        <PrimaryButton disabled={current() === undefined || reviewBusy()} onClick={apply}>
          {t(I18N_KEYS.CHANGE_REVIEW_SCOPE_CHANGE_APPLY)}
        </PrimaryButton>
        <BareButton onClick={props.onDone}>
          {t(I18N_KEYS.CHANGE_REVIEW_SCOPE_CHANGE_CANCEL)}
        </BareButton>
      </div>
    </fieldset>
  );
}
