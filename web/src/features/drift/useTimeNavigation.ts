import { createSignal, onCleanup, onMount } from "solid-js";
import { WHEEL_EVENT, ZOOM } from "./consts";
import type { TimeView } from "./geometry";

const PRIMARY_BUTTON = 0;

/** Mouse navigation of the time axis: the wheel zooms around the pointer, a drag with the primary
 * button moves the drawing. `onZoom` gets the wheel notches and the pointer place in pixels from the
 * left edge of the chart; `onView` gets the moved view. */
export function useTimeNavigation(
  area: () => HTMLElement | undefined,
  view: () => TimeView,
  onView: (view: TimeView) => void,
  onZoom: (notches: number, at: number) => void,
) {
  const [dragging, setDragging] = createSignal(false);
  const onWheel = (event: WheelEvent) => {
    event.preventDefault();
    const left = area()?.getBoundingClientRect().left ?? 0;
    onZoom(event.deltaY / ZOOM.notch, event.clientX - left);
  };
  onMount(() => area()?.addEventListener(WHEEL_EVENT, onWheel, { passive: false }));
  onCleanup(() => area()?.removeEventListener(WHEEL_EVENT, onWheel));
  return {
    grabbing: dragging,
    start: (event: PointerEvent) => {
      if (event.button === PRIMARY_BUTTON && view().zoom > ZOOM.min) {
        setDragging(true);
        area()?.setPointerCapture(event.pointerId);
      }
    },
    move: (event: PointerEvent) => {
      if (dragging()) {
        onView({ ...view(), offset: view().offset + event.movementX });
      }
    },
    stop: () => setDragging(false),
  };
}
