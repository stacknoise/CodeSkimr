import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { hasInstruction, hasInstructionAbove } from "./place";
import styles from "./Dot.module.css";

/** The small dot of a row of the explorer tree where an instruction is written for the symbol or
 * the module (mock 56 c). */
export function InstructionDot(props: { row: { kind: string; name: string } | null }) {
  return (
    <Show
      when={hasInstruction(props.row)}
      fallback={
        <Show when={hasInstructionAbove(props.row)}>
          <span
            class={`${styles.dot} ${styles.above}`}
            role="img"
            title={t(I18N_KEYS.INSTR_PLACE_MARK_ABOVE)}
            aria-label={t(I18N_KEYS.INSTR_PLACE_MARK_ABOVE)}
          />
        </Show>
      }
    >
      <span
        class={styles.dot}
        role="img"
        title={t(I18N_KEYS.INSTR_PLACE_MARK)}
        aria-label={t(I18N_KEYS.INSTR_PLACE_MARK)}
      />
    </Show>
  );
}
