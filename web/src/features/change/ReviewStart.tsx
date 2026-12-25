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
import styles from "./ReviewTab.module.css";

/** The words of a choice: its title and its note. */
const SCOPE_TEXT: Record<ScopeChoice["id"], { title: MessageKey; note: MessageKey }> = {
  [SCOPE.release]: {
    title: I18N_KEYS.CHANGE_REVIEW_SCOPE_RELEASE,
    note: I18N_KEYS.CHANGE_REVIEW_SCOPE_RELEASE_NOTE,
  },
  [SCOPE.last]: {
    title: I18N_KEYS.CHANGE_REVIEW_SCOPE_LAST,
    note: I18N_KEYS.CHANGE_REVIEW_SCOPE_LAST_NOTE,
  },
  [SCOPE.own]: {
    title: I18N_KEYS.CHANGE_REVIEW_SCOPE_OWN,
    note: I18N_KEYS.CHANGE_REVIEW_SCOPE_OWN_NOTE,
  },
};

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

/** One way to start: a radio with its title, the pill on the one to go with, and its note. */
function Choice(props: {
  choice: ScopeChoice;
  checked: boolean;
  recommended: boolean;
  onPick: () => void;
}) {
  const name = () => props.choice.subject ?? "";
  return (
    <label class={styles.scopeChoice}>
      <input type="radio" name={SCOPE_GROUP} checked={props.checked} onChange={props.onPick} />
      <span>
        <strong>{t(SCOPE_TEXT[props.choice.id].title, { name: name() })}</strong>
        <Show when={props.recommended}>
          <Pill tone={TONE.accent}>{t(I18N_KEYS.CHANGE_REVIEW_SCOPE_RECOMMENDED)}</Pill>
        </Show>
        <span class={styles.scopeNote}>
          {t(SCOPE_TEXT[props.choice.id].note, { name: name() })}
        </span>
      </span>
    </label>
  );
}

/** The choice "What should be reviewed?" (mock 150): everything since the newest release, since the
 * last review or the snapshots the view has picked, and the name and the button that start it. */
export function ReviewStart(props: { project: number }) {
  const state = useStart(props.project);
  return (
    <fieldset class={styles.scope}>
      <legend class={styles.scopeTitle}>{t(I18N_KEYS.CHANGE_REVIEW_SCOPE_TITLE)}</legend>
      <For each={state.choices()}>
        {(choice) => (
          <Choice
            choice={choice}
            checked={choice.id === state.current()?.id}
            recommended={choice.id === state.choices()[0]?.id}
            onPick={() => state.setChosen(choice.id)}
          />
        )}
      </For>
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
