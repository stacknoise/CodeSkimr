import { createSignal, onCleanup, onMount } from "solid-js";
import { isTyping } from "../../shared/keys/keydown";
import { BUTTON_MIDDLE, BUTTON_PRIMARY, BUTTON_TAG, KEY, MOVING_IDLE_MS } from "./consts";
import type { View } from "./types";
import { notches, pan, zoomAt } from "./viewport";

/** The handler of the space key: while it is held, the map pans instead of pressing a box. */
function spaceHandler(down: boolean, set: (down: boolean) => void): (event: KeyboardEvent) => void {
  return (event) => {
    if (event.key === KEY.pan && !isTyping(event.target)) {
      // Space on a focused box would press it when released: it pans instead.
      event.preventDefault();
      set(down);
    }
  };
}

/** Puts the wheel and key listeners on while the screen lives. */
function useListeners(
  area: () => HTMLElement | undefined,
  onWheel: (event: WheelEvent) => void,
  keydown: (event: KeyboardEvent) => void,
  keyup: (event: KeyboardEvent) => void,
): void {
  onMount(() => {
    area()?.addEventListener("wheel", onWheel, { passive: false });
    document.addEventListener("keydown", keydown);
    document.addEventListener("keyup", keyup);
  });
  onCleanup(() => {
    area()?.removeEventListener("wheel", onWheel);
    document.removeEventListener("keydown", keydown);
    document.removeEventListener("keyup", keyup);
  });
}

/** Whether the primary button went down on the empty ground and not on a card or a box. */
function onBackground(event: PointerEvent): boolean {
  const target = event.target;
  return (
    event.button === BUTTON_PRIMARY && !(target instanceof Element && target.closest(BUTTON_TAG))
  );
}

/** Mouse navigation of the map: the wheel zooms around the pointer; dragging the background with
 * the primary button, with the middle button or with the space key held pans. Returns the
 * handlers for the pointer and whether a drag is possible or running (for the cursor). */
export function useNavigation(
  area: () => HTMLElement | undefined,
  view: () => View,
  onView: (view: View) => void,
) {
  const [spaceDown, setSpaceDown] = createSignal(false);
  const [dragging, setDragging] = createSignal(false);
  const [wheeling, setWheeling] = createSignal(false);
  let idle: ReturnType<typeof setTimeout> | undefined;
  onCleanup(() => clearTimeout(idle));
  const onWheel = (event: WheelEvent) => {
    event.preventDefault();
    // While the wheel turns, the stage is a layer of its own (`moving`), so that zooming moves
    // a picture and does not draw every strand again; the picture is drawn sharp once it rests.
    setWheeling(true);
    clearTimeout(idle);
    idle = setTimeout(() => setWheeling(false), MOVING_IDLE_MS);
    const rect = area()?.getBoundingClientRect();
    const at = { x: event.clientX - (rect?.left ?? 0), y: event.clientY - (rect?.top ?? 0) };
    onView(zoomAt(view(), notches(event.deltaY), at));
  };
  const keydown = spaceHandler(true, setSpaceDown);
  const keyup = spaceHandler(false, setSpaceDown);
  useListeners(area, onWheel, keydown, keyup);
  return {
    grabbing: () => spaceDown() || dragging(),
    /** Whether the picture is being moved or zoomed right now (for `will-change` on the stage). */
    moving: () => dragging() || wheeling(),
    start: (event: PointerEvent) => {
      if (spaceDown() || event.button === BUTTON_MIDDLE || onBackground(event)) {
        event.preventDefault();
        setDragging(true);
        area()?.setPointerCapture(event.pointerId);
      }
    },
    move: (event: PointerEvent) => {
      if (dragging()) {
        onView(pan(view(), event.movementX, event.movementY));
      }
    },
    stop: () => setDragging(false),
  };
}
