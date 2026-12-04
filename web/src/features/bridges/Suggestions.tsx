import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { suggestedData } from "./bridges";
import { openDialog } from "./dialog";
import { inputOf } from "./edit";
import { sideText } from "./RuleCard";
import type { SuggestedRule } from "./types";
import styles from "./BridgesScreen.module.css";

/** One draft: its name, contract and file, and the button that opens it as a new rule. The button is off while a scan runs. The draft names no language, so the dialog asks for them. */
function Draft(props: { draft: SuggestedRule; running: boolean }) {
  return (
    <div class={styles.rule}>
      <div class={styles.main}>
        <div class={styles.name}>{props.draft.name}</div>
        <div class={styles.contract}>{props.draft.contract}</div>
        <div class={styles.contract}>
          {t(I18N_KEYS.BRIDGES_SUGGEST_SOURCE, { file: props.draft.source })} ·{" "}
          {sideText(props.draft.provider)}
        </div>
      </div>
      <Button
        disabled={props.running}
        title={t(props.running ? I18N_KEYS.BRIDGES_RUNNING : I18N_KEYS.BRIDGES_ACCEPT_HINT)}
        onClick={() => openDialog({ index: null, draft: inputOf(props.draft), remove: false })}
      >
        {t(I18N_KEYS.BRIDGES_ACCEPT)}
      </Button>
    </div>
  );
}

/** The drafts of rules from the files of the project; nothing links until the user accepts one as
 * a rule. */
export function Suggestions(props: { running: boolean }) {
  return (
    <Show when={suggestedData()}>
      {(found) => (
        <Show when={found().suggestions.length > 0 || found().left_out > 0}>
          <section class={styles.card} aria-label={t(I18N_KEYS.BRIDGES_SUGGEST_TITLE)}>
            <div class={styles.cardTitle}>
              {t(I18N_KEYS.BRIDGES_SUGGEST_TITLE)} · {found().suggestions.length}
            </div>
            <For each={found().suggestions}>
              {(draft) => <Draft draft={draft} running={props.running} />}
            </For>
            <Show when={found().truncated || found().search_cut}>
              <div class={styles.foot}>{t(I18N_KEYS.BRIDGES_SUGGEST_CUT)}</div>
            </Show>
            <Show when={found().left_out > 0}>
              <div class={styles.foot}>
                {t(I18N_KEYS.BRIDGES_SUGGEST_LEFT_OUT, { count: found().left_out })}
              </div>
            </Show>
          </section>
        </Show>
      )}
    </Show>
  );
}
