import { createEffect, createSignal, on } from "solid-js";
import { activeProject } from "../../shared/project/active";
import { PLACES_KEY_JOIN, PLACES_VIEW_NAME } from "./consts";
import { graphData } from "./graph";
import type { ModuleEdge } from "./types";
import { keepView, recall } from "./viewMemory";

const [opened, setOpened] = createSignal<ReadonlySet<string>>(new Set());

/** The key of the list of places of a dependency. */
export function placesKey(edge: ModuleEdge): string {
  return `${edge.from}${PLACES_KEY_JOIN}${edge.to}`;
}

/** Whether the list of places with this key is open. */
export function placesOpen(key: string): boolean {
  return opened().has(key);
}

/** Opens or closes the list of places with this key. */
export function setPlacesOpen(key: string, open: boolean): void {
  setOpened((now) => {
    const next = new Set(now);
    if (open) next.add(key);
    else next.delete(key);
    return next;
  });
}

/** Keeps the lists of places that are open in the entry of the history and opens them again when
 * the user comes back, once the page is drawn (ADR 0157). A page that opens fresh starts closed. */
export function usePlacesMemory(): void {
  setOpened(new Set<string>());
  const remembered = recall<{ keys: string[] }>(PLACES_VIEW_NAME);
  const [waiting, setWaiting] = createSignal(true);
  createEffect(
    on(graphData, (data) => {
      const project = activeProject();
      if (data === null || project === null || !waiting()) {
        return;
      }
      setWaiting(false);
      setOpened(new Set(remembered(project)?.keys ?? []));
    }),
  );
  keepView<{ keys: string[] }>(PLACES_VIEW_NAME, activeProject, () =>
    waiting() ? null : { keys: [...opened()] },
  );
}
