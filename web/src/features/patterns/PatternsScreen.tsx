import { createMemo, For, type Resource, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { count } from "../projects/format";
import { projects } from "../projects/projects";
import { currentLanguage } from "../../shared/i18n/i18n";
import { CATEGORIES } from "./consts";
import { LESSONS } from "./lessons.generated";
import { LessonView } from "./LessonView";
import { lesson, openLesson, showPlacesOf } from "./patterns";
import { createPatternPlaces } from "./places";
import type { PatternsAnswer } from "./types";
import styles from "./PatternsScreen.module.css";

type Places = Resource<PatternsAnswer | undefined>;

/** How many places of a pattern the project has; `null` while they are not known. */
function placesOf(places: Places, pattern: string): number | null {
  const answer = places.latest;
  return answer === undefined ? null : answer.places.filter((p) => p.pattern === pattern).length;
}

/** Whether the rule of a pattern is not measured yet (ADR 0152): the places say so. */
function experimentalIn(places: Places, pattern: string): boolean {
  return (places.latest?.places ?? []).some((p) => p.pattern === pattern && p.experimental);
}

/** The count of the places of a pattern; a press shows them in the page "Patterns in the project". */
function Count(props: { places: Places; pattern: string }) {
  return (
    <Show when={placesOf(props.places, props.pattern)}>
      {(found) => (
        <Show when={found() > 0}>
          <button
            type="button"
            class={styles.count}
            title={t(I18N_KEYS.PATTERNS_CATALOGUE_PLACES, {
              count: count(found(), currentLanguage()),
            })}
            onClick={() => showPlacesOf(props.pattern)}
          >
            {count(found(), currentLanguage())}
            <Show when={experimentalIn(props.places, props.pattern)}>
              {" "}
              {t(I18N_KEYS.PATTERNS_EXPERIMENTAL)}
            </Show>
          </button>
        </Show>
      )}
    </Show>
  );
}

/** The list of the lessons, grouped by category. */
function PatternList(props: { places: Places }) {
  return (
    <nav class={styles.list} aria-label={t(I18N_KEYS.PATTERNS_LIST_LABEL)}>
      <For each={CATEGORIES}>
        {(category) => (
          <Show when={LESSONS.some((l) => l.category === category.id)}>
            <h2 class={styles.group}>{t(category.label)}</h2>
            <For each={LESSONS.filter((l) => l.category === category.id)}>
              {(item) => (
                <div>
                  <button
                    type="button"
                    aria-current={lesson()?.id === item.id}
                    class={cx(styles.item, lesson()?.id === item.id && styles.on)}
                    onClick={() => openLesson(item)}
                  >
                    {t(item.title)}
                  </button>
                  <Count places={props.places} pattern={item.id} />
                </div>
              )}
            </For>
          </Show>
        )}
      </For>
    </nav>
  );
}

/** The screen "Design patterns": a lesson per pattern, step by step (ADR 0152, mock 69 B). It needs
 * no project and no scan and reads nothing from the server, except the counts of the places
 * beside the patterns when a scanned project is open. */
export function PatternsScreen() {
  const row = createMemo(() => projects().find((candidate) => candidate.id === activeProject()));
  const places = createPatternPlaces(row);
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.PATTERNS_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.PATTERNS_SUBTITLE)}</p>
      </header>
      <div class={styles.layout}>
        <PatternList places={places} />
        <Show when={lesson()}>{(shown) => <LessonView lesson={shown()} />}</Show>
      </div>
    </>
  );
}
