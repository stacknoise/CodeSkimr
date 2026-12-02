import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { cx } from "../../shared/ui/cx";
import { ignoreWhiteSpace, setIgnoreWhiteSpace } from "./compare";
import type { CompareAnswer } from "./types";
import styles from "./CompareScreen.module.css";

/** The counts of the rows that differ, as three pills. */
function Counts(props: { answer: CompareAnswer }) {
  return (
    <>
      <Pill tone={TONE.bad}>
        {t(I18N_KEYS.SYMBOLCOMPARE_REMOVED, { count: props.answer.removed })}
      </Pill>
      <Pill tone={TONE.good}>
        {t(I18N_KEYS.SYMBOLCOMPARE_ADDED, { count: props.answer.added })}
      </Pill>
      <Pill tone={TONE.warn}>
        {t(I18N_KEYS.SYMBOLCOMPARE_CHANGED, { count: props.answer.changed })}
      </Pill>
    </>
  );
}

/** The switch between plain code and code with the differences marked. */
function ViewSwitch(props: { marks: boolean; onMarks: (on: boolean) => void }) {
  return (
    <span class={styles.seg}>
      <button
        type="button"
        class={cx(!props.marks && styles.on)}
        onClick={() => props.onMarks(false)}
      >
        {t(I18N_KEYS.SYMBOLCOMPARE_VIEW_SIDE)}
      </button>
      <button
        type="button"
        class={cx(props.marks && styles.on)}
        onClick={() => props.onMarks(true)}
      >
        {t(I18N_KEYS.SYMBOLCOMPARE_VIEW_MARKS)}
      </button>
    </span>
  );
}

/** What the rows say: the counts, that the lines are equal, or that they were not compared. */
function Verdict(props: { answer: CompareAnswer }) {
  const none = () => props.answer.removed + props.answer.added + props.answer.changed === 0;
  return (
    <Show
      when={!props.answer.rows_skipped}
      fallback={<span class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_SKIPPED)}</span>}
    >
      <Show
        when={!none()}
        fallback={<span class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_EQUAL)}</span>}
      >
        <Counts answer={props.answer} />
      </Show>
    </Show>
  );
}

/** The bar over the code: marks on or off, the counts, white space, and the step to the previous
 * and the next difference. */
export function Summary(props: {
  answer: CompareAnswer;
  marks: boolean;
  onMarks: (on: boolean) => void;
  onStep: (back: boolean) => void;
}) {
  const none = () => props.answer.removed + props.answer.added + props.answer.changed === 0;
  const stepTip = () => (none() ? t(I18N_KEYS.SYMBOLCOMPARE_STEP_NONE) : undefined);
  return (
    <div class={cx(styles.card, styles.summary)}>
      <ViewSwitch marks={props.marks} onMarks={props.onMarks} />
      <Verdict answer={props.answer} />
      <span class={styles.spacer} />
      <label class={styles.toggle}>
        <input
          type="checkbox"
          checked={ignoreWhiteSpace()}
          onChange={(event) => setIgnoreWhiteSpace(event.currentTarget.checked)}
        />
        {t(I18N_KEYS.SYMBOLCOMPARE_IGNORE_WHITE_SPACE)}
      </label>
      <button type="button" disabled={none()} title={stepTip()} onClick={() => props.onStep(true)}>
        {t(I18N_KEYS.SYMBOLCOMPARE_PREVIOUS)}
      </button>
      <button type="button" disabled={none()} title={stepTip()} onClick={() => props.onStep(false)}>
        {t(I18N_KEYS.SYMBOLCOMPARE_NEXT)}
      </button>
    </div>
  );
}
