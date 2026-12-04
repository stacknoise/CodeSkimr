import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import styles from "./PatternsScreen.module.css";
import { PageHead } from "./PageHead";
import { createOpenPlaces, scanned } from "./places";
import { PlacesTab } from "./PlacesTab";

/** The screen "Patterns in the project" (ADR 0152, mock 69 D): the places of the newest scan where
 * the code looks like a pattern. The rail shuts it while no project is open; a project that was
 * never scanned gets a note instead of an empty list. */
export function PatternPlacesScreen() {
  const { row, places } = createOpenPlaces();
  const head = () => (
    <PageHead
      title={I18N_KEYS.PATTERNS_PLACES_TITLE}
      subtitle={I18N_KEYS.PATTERNS_PLACES_SUBTITLE}
    />
  );
  return (
    <Show
      when={scanned(row()) ? row() : undefined}
      fallback={
        <div class={styles.placesMain}>
          {head()}
          <NoticeBox text={t(I18N_KEYS.PATTERNS_PLACES_NO_SCAN)} />
        </div>
      }
    >
      {(shown) => <PlacesTab row={shown()} answer={places} head={head()} />}
    </Show>
  );
}
