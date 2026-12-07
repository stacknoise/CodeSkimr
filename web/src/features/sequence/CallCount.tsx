// explorer-jump: it only prints the name of the start symbol in a sentence; the symbol itself jumps in SequenceView.
import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { SequenceAnswer } from "./types";
import styles from "./Sequence.module.css";

/** The line over the picture: how many calls in how many classes, and what the limit cut. */
export function CallCount(props: { answer: SequenceAnswer; shown: number; classes: number }) {
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.SEQUENCE_COUNT, {
          name: props.answer.start.qualified_name,
          depth: props.answer.depth,
          calls: props.shown,
          classes: props.classes,
        })}
      </p>
      <Show when={props.answer.cut > 0}>
        <p class={styles.note}>{t(I18N_KEYS.SEQUENCE_CUT, { count: props.answer.cut })}</p>
      </Show>
    </>
  );
}
