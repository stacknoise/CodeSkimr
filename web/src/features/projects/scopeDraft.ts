import { createSignal } from "solid-js";
import type { ScopeChoice } from "./scope";

const [drafts, setDrafts] = createSignal<ReadonlyMap<number, ScopeChoice>>(new Map());

/** The choice on the scope page of a project that is not saved yet, `undefined` if there is none.
 * It outlives the tab, so leaving the page does not lose it. */
export function scopeDraftOf(project: number): ScopeChoice | undefined {
  return drafts().get(project);
}

/** Keeps the unsaved choice of a project, or forgets it with `null`. */
export function keepScopeDraft(project: number, choice: ScopeChoice | null): void {
  setDrafts((previous) => {
    const next = new Map(previous);
    if (choice === null) {
      next.delete(project);
    } else {
      next.set(project, choice);
    }
    return next;
  });
}
