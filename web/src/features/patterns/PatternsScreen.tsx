import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { CATEGORIES } from "./consts";
import { LESSONS } from "./lessons.generated";
import { LessonView } from "./LessonView";
import { lesson, openLesson } from "./patterns";
import styles from "./PatternsScreen.module.css";

/** The list of the lessons, grouped by category. */
function PatternList() {
  return (
    <nav class={styles.list} aria-label={t(I18N_KEYS.PATTERNS_LIST_LABEL)}>
      <For each={CATEGORIES}>
        {(category) => (
          <Show when={LESSONS.some((l) => l.category === category.id)}>
            <h2 class={styles.group}>{t(category.label)}</h2>
            <For each={LESSONS.filter((l) => l.category === category.id)}>
              {(item) => (
                <button
                  type="button"
                  aria-current={lesson()?.id === item.id}
                  class={cx(styles.item, lesson()?.id === item.id && styles.on)}
                  onClick={() => openLesson(item)}
                >
                  {t(item.title)}
                </button>
              )}
            </For>
          </Show>
        )}
      </For>
    </nav>
  );
}

/** The screen "Design patterns": a lesson per pattern, step by step (ADR 0152, mock 69 B). It
 * needs no project and no scan and reads nothing from the server. */
export function PatternsScreen() {
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.PATTERNS_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.PATTERNS_SUBTITLE)}</p>
      </header>
      <div class={styles.layout}>
        <PatternList />
        <Show when={lesson()}>{(current) => <LessonView lesson={current()} />}</Show>
      </div>
    </>
  );
}
