import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { KIND } from "./consts";
import { isOn, reset, result, run, togglePart } from "./patterns";
import { nothingRuns } from "./tryout";
import type { Lesson, LessonPart } from "./types";
import styles from "./PatternsScreen.module.css";

/** One part of the example: its switch, its name and what it does. */
function PartRow(props: { lesson: Lesson; part: LessonPart }) {
  const on = () => isOn(props.lesson, props.part.id);
  const label = () =>
    t(on() ? I18N_KEYS.PATTERNS_TRYOUT_PART_ON : I18N_KEYS.PATTERNS_TRYOUT_PART_OFF, {
      name: props.part.name,
    });
  return (
    <li class={styles.row}>
      <button
        type="button"
        role="switch"
        aria-checked={on()}
        aria-label={label()}
        class={cx(styles.switch, on() && styles.on)}
        onClick={() => togglePart(props.part.id)}
      />
      <code>{props.part.name}</code>
      <span class={styles.hint}>{t(props.part.note)}</span>
    </li>
  );
}

/** The part "Try it": switch the parts of the example on and off and run it. The lesson only
 * shows what the example would do; no code is executed. */
export function Tryout(props: { lesson: Lesson }) {
  return (
    <section class={styles.card}>
      <header class={styles.row}>
        <h3>{t(I18N_KEYS.PATTERNS_TRYOUT_TITLE)}</h3>
        <span class={styles.fill} />
        <span class={styles.hint}>
          {t(I18N_KEYS.PATTERNS_TRYOUT_EVENT, { event: props.lesson.tryout.event })}
        </span>
        <button
          type="button"
          class={cx(styles.button, styles.primary)}
          onClick={() => run(props.lesson)}
        >
          {t(I18N_KEYS.PATTERNS_TRYOUT_RUN)}
        </button>
        <button type="button" class={styles.button} onClick={() => reset(props.lesson)}>
          {t(I18N_KEYS.PATTERNS_TRYOUT_RESET)}
        </button>
      </header>
      <p class={styles.hint}>{t(I18N_KEYS.PATTERNS_TRYOUT_HINT)}</p>
      <ul class={styles.parts}>
        <For each={props.lesson.tryout.parts}>
          {(part) => <PartRow lesson={props.lesson} part={part} />}
        </For>
      </ul>
      <Log />
    </section>
  );
}

/** What the last run did, or a line that says what to do. */
function Log() {
  return (
    <output class={styles.log}>
      <Show
        when={result()}
        fallback={<span class={styles.hint}>{t(I18N_KEYS.PATTERNS_TRYOUT_EMPTY)}</span>}
      >
        {(lines) => (
          <>
            <Show when={nothingRuns(lines())}>
              <div class={styles.hint}>{t(I18N_KEYS.PATTERNS_TRYOUT_NONE)}</div>
            </Show>
            <For each={lines()}>
              {(line) => (
                <div class={cx(line.kind === KIND.skipped && styles.hint)}>
                  {line.kind === KIND.ran
                    ? `${line.name}: ${line.text}`
                    : t(I18N_KEYS.PATTERNS_TRYOUT_SKIPPED, { name: line.name })}
                </div>
              )}
            </For>
          </>
        )}
      </Show>
    </output>
  );
}
