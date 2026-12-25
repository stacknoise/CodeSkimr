import { createMemo, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PrimaryButton } from "../../shared/ui/Button";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { TextInput } from "../../shared/ui/TextInput";
import { changePicked, changeReleases, newestSnapshot } from "./change";
import { REVIEW_NAME_MAX } from "./consts";
import { reviewBusy, reviewList, startReview } from "./review";
import { SCOPE, SCOPE_GROUP } from "./reviewConsts";
import { type ScopeChoice, scopeChoices } from "./reviewScopes";
import { ScopeChoices } from "./ScopeChoices";
import styles from "./ReviewTab.module.css";

/** The name a review gets when the field is left empty: "Since" and the release or review the
 * base comes from. */
function defaultName(choice: ScopeChoice): string {
  const text =
    choice.subject === null
      ? t(I18N_KEYS.CHANGE_REVIEW_DEFAULT_NAME_OWN)
      : t(I18N_KEYS.CHANGE_REVIEW_DEFAULT_NAME, { name: choice.subject });
  return text.slice(0, REVIEW_NAME_MAX);
}

/** What the card holds: the ways to start, the one that is chosen and the name of the review. */
function useStart(project: number) {
  const choices = createMemo(() =>
    scopeChoices({
      releases: changeReleases(),
      reviews: reviewList() ?? [],
      newest: newestSnapshot(),
      picked: changePicked(),
    }),
  );
  const [chosen, setChosen] = createSignal<ScopeChoice["id"] | null>(null);
  const [name, setName] = createSignal("");
  const current = () => choices().find((each) => each.id === chosen()) ?? choices()[0];
  const finalName = () => {
    const choice = current();
    return name().trim() || (choice === undefined ? "" : defaultName(choice));
  };
  const start = () => {
    const choice = current();
    if (choice !== undefined) {
      void startReview(project, finalName(), choice.selection).then((started) => {
        if (started) {
          setName("");
        }
      });
    }
  };
  return { choices, current, setChosen, name, setName, finalName, start };
}

/** The choice "What should be reviewed?" (mock 150): everything since the newest release, since the
 * last review or the snapshots the view has picked, and the name and the button that start it. */
export function ReviewStart(props: { project: number }) {
  const state = useStart(props.project);
  return (
    <fieldset class={styles.scope}>
      <legend class={styles.scopeTitle}>{t(I18N_KEYS.CHANGE_REVIEW_SCOPE_TITLE)}</legend>
      <ScopeChoices choices={state.choices()} current={state.current()} onPick={state.setChosen} />
      <div class={styles.start}>
        <TextInput
          value={state.name()}
          maxLength={REVIEW_NAME_MAX}
          placeholder={state.finalName() || t(I18N_KEYS.CHANGE_REVIEW_NAME_PLACEHOLDER)}
          aria-label={t(I18N_KEYS.CHANGE_REVIEW_NAME_LABEL)}
          onInput={(event) => state.setName(event.currentTarget.value)}
        />
        <Show when={state.current()}>
          <PrimaryButton disabled={state.finalName() === "" || reviewBusy()} onClick={state.start}>
            {t(I18N_KEYS.CHANGE_REVIEW_START)}
          </PrimaryButton>
        </Show>
      </div>
    </fieldset>
  );
}
