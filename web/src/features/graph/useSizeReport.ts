import { onCleanup, onMount } from "solid-js";
import type { Size } from "./types";

function sizeOf(element: HTMLElement): Size {
  return { width: element.clientWidth, height: element.clientHeight };
}

/** Reports the size of the area now and whenever it changes. */
export function useSizeReport(
  area: () => HTMLElement | undefined,
  onSize: (size: Size) => void,
): void {
  onMount(() => {
    const element = area();
    if (!element) {
      return;
    }
    const observer =
      typeof ResizeObserver === "undefined"
        ? null
        : new ResizeObserver(() => onSize(sizeOf(element)));
    observer?.observe(element);
    onSize(sizeOf(element));
    onCleanup(() => observer?.disconnect());
  });
}
