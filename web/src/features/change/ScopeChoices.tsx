import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { SCOPE, SCOPE_GROUP } from "./reviewConsts";
import type { ScopeChoice } from "./reviewScopes";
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

/** The ways to choose what a review covers, as radios: the first is the one to go with. */
export function ScopeChoices(props: {
  choices: readonly ScopeChoice[];
  current: ScopeChoice | undefined;
  onPick: (id: ScopeChoice["id"]) => void;
}) {
  return (
    <For each={props.choices}>
      {(choice) => (
        <Choice
          choice={choice}
          checked={choice.id === props.current?.id}
          recommended={choice.id === props.choices[0]?.id}
          onPick={() => props.onPick(choice.id)}
        />
      )}
    </For>
  );
}
