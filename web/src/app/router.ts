import { createSignal } from "solid-js";
import { POPSTATE_EVENT } from "./consts";

const [path, setPath] = createSignal(window.location.pathname);

window.addEventListener(POPSTATE_EVENT, () => setPath(window.location.pathname));

/** The path of the page, for choosing the screen. */
export const currentPath = path;

const leaveHooks = new Set<() => void>();

/** Calls `hook` just before the app moves on to another screen, while the entry of the history
 * still belongs to the screen that is left; returns the function that removes it. A screen uses it
 * to write its last state (ADR 0157). */
export function onBeforeNavigate(hook: () => void): () => void {
  leaveHooks.add(hook);
  return () => leaveHooks.delete(hook);
}

/** Shows the screen of `to` without loading the page again. */
export function navigate(to: string): void {
  if (to !== path()) {
    leaveHooks.forEach((hook) => hook());
    window.history.pushState(null, document.title, to);
    setPath(to);
  }
}

/** The address a link to `path` carries. */
export function hrefOf(path: string): string {
  return path;
}
