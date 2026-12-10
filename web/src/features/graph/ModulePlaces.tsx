import { createEffect, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { LinkButton } from "../../shared/ui/Button";
import { filesWanted, loadPlaces } from "./graph";
import { placesKey, placesOpen, setPlacesOpen } from "./placesMemory";
import { PlacesTable } from "./PlacesTable";
import type { ModuleEdge, PlacesData } from "./types";
import styles from "./ModulePlaces.module.css";

function List(props: { found: PlacesData; edge: ModuleEdge }) {
  const left = () => props.found.total - props.found.places.length;
  return (
    <>
      <PlacesTable places={props.found.places} edge={props.edge} />
      <Show when={left() > 0}>
        <p class={styles.more}>{t(I18N_KEYS.GRAPH_MODULES_PLACES_MORE, { count: left() })}</p>
      </Show>
    </>
  );
}

/** The button that opens the places of a dependency between two modules, with what it found; on the
 * file level a note says that they are not listed. The
 * places are asked for once, when the button is pressed the first time. */
export function EdgePlaces(props: { project: number; edge: ModuleEdge }) {
  return (
    <Show
      when={!filesWanted()}
      fallback={<p class={styles.more}>{t(I18N_KEYS.GRAPH_UNIT_FILES_PLACES)}</p>}
    >
      <ModuleEdgePlaces {...props} />
    </Show>
  );
}

/** The button of the places of a dependency between two modules. */
function ModuleEdgePlaces(props: { project: number; edge: ModuleEdge }) {
  const key = () => placesKey(props.edge);
  const open = () => placesOpen(key());
  const [found, setFound] = createSignal<PlacesData | null>(null);
  const [failed, setFailed] = createSignal(false);
  const toggle = () => setPlacesOpen(key(), !open());
  // The places are asked for once, when the list is opened the first time (also after "back").
  createEffect(async () => {
    if (open() && found() === null) {
      try {
        setFound(await loadPlaces(props.project, props.edge));
        setFailed(false);
      } catch {
        setFailed(true);
      }
    }
  });
  return (
    <div class={styles.places}>
      <LinkButton aria-expanded={open()} onClick={toggle}>
        {open()
          ? t(I18N_KEYS.GRAPH_MODULES_PLACES_HIDE)
          : t(I18N_KEYS.GRAPH_MODULES_PLACES_SHOW, { count: props.edge.count })}
      </LinkButton>
      <Show when={open()}>
        <Show when={failed()}>
          <p class={styles.more} role="alert">
            {t(I18N_KEYS.GRAPH_MODULES_PLACES_FAILED)}
          </p>
        </Show>
        <Show when={found()}>{(list) => <List found={list()} edge={props.edge} />}</Show>
      </Show>
    </div>
  );
}
