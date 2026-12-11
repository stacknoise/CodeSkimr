import { createEffect, onCleanup } from "solid-js";
import { onBeforeNavigate } from "../../app/router";
import { peekView, viewIfCurrent, writeView } from "../../shared/navigation/screenState";
import { VIEW_SAVE_MS } from "./consts";
import { graphData } from "./graph";

/** The newest snapshot of the picture drawn: a view written for another one is stale. */
function generation(): number {
  return graphData()?.snapshot ?? 0;
}

/** Reads what the entry of the history holds under `name` now (before the screen writes its own
 * state) and returns the function that gives it back for a project: the view that was written for
 * this project and this snapshot, else `null`, because after a scan the things it names may be gone
 * (ADR 0157). */
export function recall<T>(name: string): (project: number) => T | null {
  const stored = peekView<T>(name);
  return (project) => viewIfCurrent(stored, project, generation());
}

/** Keeps `data` in the entry of the history under `name`, a short pause after it last changed and
 * once more before the app moves on. `data` is `null` while the screen is not ready to be kept. */
export function keepView<T>(
  name: string,
  project: () => number | null,
  data: () => T | null,
): void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const save = () => {
    const id = project();
    const now = data();
    if (id !== null && now !== null) {
      writeView<T>(name, { project: id, generation: generation(), data: now });
    }
  };
  createEffect(() => {
    data();
    clearTimeout(timer);
    timer = setTimeout(save, VIEW_SAVE_MS);
  });
  onCleanup(onBeforeNavigate(save));
  onCleanup(() => clearTimeout(timer));
}
