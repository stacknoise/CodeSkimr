import { ARIA_ROLE } from "../../shared/ui/consts";
import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { BareButton } from "../../shared/ui/Button";
import { STEP_ID_PREFIX, STEP_MOVE } from "./consts";
import { goToStep, stepIndex } from "./patterns";
import type { Lesson } from "./types";
import styles from "./PatternsScreen.module.css";

const NUMBER_OFFSET = 1;
const TAB_STOP = { on: 0, off: -1 } as const;

/** Moves to the neighbour step on an arrow key and puts the focus on its button. */
function move(event: KeyboardEvent, count: number): void {
  const by = STEP_MOVE[event.key as keyof typeof STEP_MOVE];
  if (by === undefined) {
    return;
  }
  const next = Math.min(Math.max(stepIndex() + by, 0), count - 1);
  goToStep(next, count);
  document.getElementById(`${STEP_ID_PREFIX}${next}`)?.focus();
  event.preventDefault();
}

/** The steps of a lesson as a row of buttons. The arrow keys move along them, Tab reaches the
 * chosen step only, as in every tab bar of the app. */
export function Stepper(props: { lesson: Lesson }) {
  const count = () => props.lesson.steps.length;
  return (
    <div
      class={styles.stepper}
      role="tablist"
      aria-label={t(I18N_KEYS.PATTERNS_STEPS_LABEL)}
      onKeyDown={(event) => move(event, count())}
    >
      <For each={props.lesson.steps}>
        {(step, index) => (
          <BareButton
            role={ARIA_ROLE.tab}
            id={`${STEP_ID_PREFIX}${index()}`}
            aria-selected={stepIndex() === index()}
            tabindex={stepIndex() === index() ? TAB_STOP.on : TAB_STOP.off}
            class={cx(
              styles.step,
              stepIndex() === index() && styles.on,
              index() < stepIndex() && styles.done,
            )}
            onClick={() => goToStep(index(), count())}
          >
            <span class={styles.dot}>{index() + NUMBER_OFFSET}</span>
            {t(step.title)}
          </BareButton>
        )}
      </For>
    </div>
  );
}
