import { createMemo, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { projects } from "../projects/projects";
import { createPatternPlaces, scanned } from "./places";
import { PlacesTab } from "./PlacesTab";
import styles from "./PatternsScreen.module.css";

/** The screen "Patterns in the project" (ADR 0152, mock 69 D): the places of the newest scan where
 * the code looks like a pattern. The rail shuts it while no project is open; a project that was
 * never scanned gets a note instead of an empty list. */
export function PatternPlacesScreen() {
  const row = createMemo(() => projects().find((candidate) => candidate.id === activeProject()));
  const places = createPatternPlaces(row);
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.PATTERNS_PLACES_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.PATTERNS_PLACES_SUBTITLE)}</p>
      </header>
      <Show
        when={scanned(row()) ? row() : undefined}
        fallback={<NoticeBox text={t(I18N_KEYS.PATTERNS_PLACES_NO_SCAN)} />}
      >
        {(shown) => <PlacesTab row={shown()} answer={places} />}
      </Show>
    </>
  );
}
