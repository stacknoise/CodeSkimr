import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { CodeView } from "./CodeView";
import { DiagramView } from "./DiagramView";
import {
  LANGUAGE_LABEL,
  LANGUAGES,
  LESSON_REGION_ID,
  LINE_BREAK,
  VIEW,
  type CodeView as CodeViewId,
} from "./consts";
import { chooseView, codeView, goToStep, language, setLanguage, stepIndex } from "./patterns";
import { Stepper } from "./Stepper";
import { Tryout } from "./Tryout";
import type { Lesson, LessonStep } from "./types";
import styles from "./PatternsScreen.module.css";

const NEXT = 1;
const BACK = -1;

/** A row of buttons of which one is chosen (the language, the view of the code). */
function Choice<Id extends string>(props: {
  label: string;
  options: readonly { id: Id; text: string }[];
  current: Id;
  onPick: (id: Id) => void;
}) {
  return (
    <div class={styles.choice} role="group" aria-label={props.label}>
      <For each={props.options}>
        {(option) => (
          <button
            type="button"
            aria-pressed={props.current === option.id}
            class={cx(styles.option, props.current === option.id && styles.on)}
            onClick={() => props.onPick(option.id)}
          >
            {option.text}
          </button>
        )}
      </For>
    </div>
  );
}

/** The most lines of any code of the lesson, so that the box of the code keeps one height. */
function tallest(lesson: Lesson): number {
  const lines = Object.values(lesson.code).flatMap((c) => [c.before, c.after]);
  return Math.max(...lines.map((text) => text.split(LINE_BREAK).length));
}

/** The title and text of every step in one cell of a grid, only the current one visible, so the
 * card keeps the height of the longest text and nothing below it moves. */
function StepTexts(props: { lesson: Lesson }) {
  return (
    <div class={styles.stack}>
      <For each={props.lesson.steps}>
        {(step, index) => (
          <div
            class={cx(styles.slot, index() !== stepIndex() && styles.hidden)}
            aria-hidden={index() !== stepIndex()}
          >
            <h3>{t(step.title)}</h3>
            <p>{t(step.text)}</p>
          </div>
        )}
      </For>
    </div>
  );
}

/** The code card of a step: the choice of view and language, and the code. */
function CodeCard(props: { lesson: Lesson; step: LessonStep }) {
  const view = (): CodeViewId => codeView(props.step.showBefore);
  const code = () => props.lesson.code[language()];
  const marked = (): [number, number] | null =>
    (view() === VIEW.without) === props.step.showBefore ? props.step.lines[language()] : null;
  return (
    <section class={styles.card}>
      <div class={styles.row}>
        <Choice
          label={t(I18N_KEYS.PATTERNS_VIEW_LABEL)}
          current={view()}
          options={[
            { id: VIEW.without, text: t(I18N_KEYS.PATTERNS_VIEW_WITHOUT) },
            { id: VIEW.with, text: t(I18N_KEYS.PATTERNS_VIEW_WITH) },
          ]}
          onPick={chooseView}
        />
        <span class={styles.fill} />
        <Choice
          label={t(I18N_KEYS.PATTERNS_LANGUAGE_LABEL)}
          current={language()}
          options={LANGUAGES.map((id) => ({ id, text: t(LANGUAGE_LABEL[id]) }))}
          onPick={setLanguage}
        />
      </div>
      <CodeView
        text={view() === VIEW.without ? code().before : code().after}
        language={language()}
        marked={marked()}
        rows={tallest(props.lesson)}
      />
    </section>
  );
}

/** The buttons "Back" and "Next" under the step. */
function StepButtons(props: { count: number }) {
  return (
    <div class={styles.row}>
      <button
        type="button"
        class={styles.button}
        disabled={stepIndex() === 0}
        onClick={() => goToStep(stepIndex() + BACK, props.count)}
      >
        {t(I18N_KEYS.PATTERNS_BACK)}
      </button>
      <button
        type="button"
        class={cx(styles.button, styles.primary)}
        disabled={stepIndex() === props.count - NEXT}
        onClick={() => goToStep(stepIndex() + NEXT, props.count)}
      >
        {t(I18N_KEYS.PATTERNS_NEXT)}
      </button>
    </div>
  );
}

/** The two cards "When it fits" and "When it does not". */
function WhenCards(props: { lesson: Lesson }) {
  return (
    <div class={styles.when}>
      <section class={styles.card}>
        <h3>{t(I18N_KEYS.PATTERNS_WHEN_LABEL)}</h3>
        <p>{t(props.lesson.when)}</p>
      </section>
      <section class={styles.card}>
        <h3>{t(I18N_KEYS.PATTERNS_WHEN_NOT_LABEL)}</h3>
        <p>{t(props.lesson.whenNot)}</p>
      </section>
    </div>
  );
}

/** One lesson: stepper, text of the step, diagram, code and the part to try out. */
export function LessonView(props: { lesson: Lesson }) {
  const step = () => props.lesson.steps[stepIndex()] ?? props.lesson.steps[0];
  return (
    <article id={LESSON_REGION_ID} class={styles.lesson} aria-label={t(props.lesson.title)}>
      <header class={styles.row}>
        <h2>{t(props.lesson.title)}</h2>
        <span class={styles.fill} />
        <span class={styles.hint}>
          {t(I18N_KEYS.PATTERNS_STEP_OF, {
            n: stepIndex() + NEXT,
            total: props.lesson.steps.length,
          })}
        </span>
      </header>
      <p class={styles.lead}>{t(props.lesson.summary)}</p>
      <Stepper lesson={props.lesson} />
      <Show when={step()}>
        {(current) => (
          <div class={styles.grid}>
            <section class={styles.card}>
              <StepTexts lesson={props.lesson} />
              <DiagramView lesson={props.lesson} step={current()} />
            </section>
            <CodeCard lesson={props.lesson} step={current()} />
          </div>
        )}
      </Show>
      <StepButtons count={props.lesson.steps.length} />
      <Tryout lesson={props.lesson} />
      <WhenCards lesson={props.lesson} />
    </article>
  );
}
