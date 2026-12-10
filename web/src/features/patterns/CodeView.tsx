import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Code } from "../../shared/code/Code";
import { cx } from "../../shared/ui/cx";
import { LANGUAGE_PATH, LINE_BREAK, type LessonLanguage } from "./consts";
import styles from "./PatternsScreen.module.css";

const FIRST_NUMBER = 1;

/** The code of an example with line numbers and the lines of the step marked. Each line is
 * coloured on its own with the syntax of its language. `marked` is `null` where the step is not
 * about this code (the other view). */
export function CodeView(props: {
  text: string;
  language: LessonLanguage;
  marked: [number, number] | null;
  /** The height the box keeps, in lines, so that it does not change from step to step. */
  rows: number;
}) {
  const rows = () => props.text.split(LINE_BREAK);
  const inRange = (number: number) =>
    props.marked !== null && number >= props.marked[0] && number <= props.marked[1];
  return (
    <div
      class={styles.code}
      style={{ "--rows": props.rows }}
      role="group"
      aria-label={t(I18N_KEYS.PATTERNS_CODE_LABEL)}
    >
      <For each={rows()}>
        {(line, index) => (
          <div class={cx(styles.line, inRange(index() + FIRST_NUMBER) && styles.marked)}>
            <span class={styles.number}>{index() + FIRST_NUMBER}</span>
            <Code path={LANGUAGE_PATH[props.language]} text={line} class={styles.text} />
          </div>
        )}
      </For>
    </div>
  );
}
