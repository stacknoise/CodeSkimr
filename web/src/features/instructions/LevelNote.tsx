import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { inheritedAnswer } from "./inheritedStore";
import styles from "./Transfer.module.css";

/** Which level a file belongs to (mock 163): the root file is the main project's, the file in a
 * sub folder the sub project's, and inherited text is never copied into the sub project's file.
 * Nothing is said for a project that is neither (ADR 0269). */
export function LevelNote() {
  return (
    <Show
      when={inheritedAnswer()?.inherited}
      fallback={
        <Show when={inheritedAnswer()?.main}>
          <p class={styles.hint}>{t(I18N_KEYS.INSTR_LEVEL_MAIN)}</p>
        </Show>
      }
    >
      {(from) => <p class={styles.hint}>{t(I18N_KEYS.INSTR_LEVEL_SUB, { main: from().name })}</p>}
    </Show>
  );
}
