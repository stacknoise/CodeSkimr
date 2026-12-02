import { createMemo, For, type Resource, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { count } from "../projects/format";
import { projects } from "../projects/projects";
import { currentLanguage } from "../../shared/i18n/i18n";
import {
  ALL_PATTERNS,
  CATEGORIES,
  TAB,
  TAB_ID_PREFIX,
  TAB_PANEL_ID,
  type PatternsTab,
} from "./consts";
import { LESSONS } from "./lessons.generated";
import { LessonView } from "./LessonView";
import { lesson, openLesson, showPlacesOf, showTab, tab } from "./patterns";
import { createPatternPlaces, scanned } from "./places";
import { PlacesTab } from "./PlacesTab";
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

/** The count of the places of a pattern; a press shows them in the tab "Patterns in the project". */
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

/** The tabs: the catalogue needs nothing, the places need a scanned project and say why not. */
function tabs(unavailable: string | null): TabItem<PatternsTab>[] {
  return [
    { id: TAB.catalogue, label: t(I18N_KEYS.PATTERNS_TAB_CATALOGUE) },
    { id: TAB.project, label: t(I18N_KEYS.PATTERNS_TAB_PROJECT), off: unavailable ?? undefined },
  ];
}

/** The screen "Design patterns": a lesson per pattern, step by step (ADR 0152, mock 69 B), and the
 * places in the project (mock 69 D). The catalogue needs no project and no scan and reads nothing
 * from the server; only the tab with the places does. */
export function PatternsScreen() {
  const row = createMemo(() => projects().find((candidate) => candidate.id === activeProject()));
  const places = createPatternPlaces(row);
  const unavailable = () => {
    if (row() === undefined) {
      return t(I18N_KEYS.PATTERNS_TAB_NO_PROJECT);
    }
    return scanned(row()) ? null : t(I18N_KEYS.PATTERNS_TAB_NO_SCAN);
  };
  const current = (): PatternsTab => (unavailable() === null ? tab() : TAB.catalogue);
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.PATTERNS_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.PATTERNS_SUBTITLE)}</p>
      </header>
      <TabBar
        tabs={tabs(unavailable())}
        current={current()}
        idPrefix={TAB_ID_PREFIX}
        label={t(I18N_KEYS.PATTERNS_TABS_LABEL)}
        onSelect={(id) => (id === TAB.project ? showPlacesOf(ALL_PATTERNS) : showTab(id))}
      />
      <div id={TAB_PANEL_ID} role="tabpanel" aria-labelledby={`${TAB_ID_PREFIX}${current()}`}>
        <Show
          when={current() === TAB.project ? row() : undefined}
          fallback={
            <div class={styles.layout}>
              <PatternList places={places} />
              <Show when={lesson()}>{(shown) => <LessonView lesson={shown()} />}</Show>
            </div>
          }
        >
          {(shown) => <PlacesTab row={shown()} answer={places} />}
        </Show>
      </div>
    </>
  );
}
