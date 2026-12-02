import { onCleanup, onMount } from "solid-js";
import { SCROLL_EVENT, SCROLL_SAVE_MS } from "./consts";

/** Calls `save` a short pause after the last scroll of the box (or of a box inside it), so that the
 * position reaches the entry of the history without a write for every pixel (ADR 0157). */
export function saveWhenScrollIdle(save: () => void, root: () => HTMLElement | undefined): void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const later = () => {
    clearTimeout(timer);
    timer = setTimeout(save, SCROLL_SAVE_MS);
  };
  onMount(() => {
    const box = root();
    box?.addEventListener(SCROLL_EVENT, later, { capture: true });
    onCleanup(() => box?.removeEventListener(SCROLL_EVENT, later, { capture: true }));
  });
  onCleanup(() => clearTimeout(timer));
}
