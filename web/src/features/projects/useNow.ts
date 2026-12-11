import { createEffect, createSignal, onCleanup } from "solid-js";
import { NOW_TICK_MS } from "./consts";

/** The current time in milliseconds. While `running()` is true it is renewed every `NOW_TICK_MS`,
 * so that "3 min ago" keeps up next to a running operation. A quiet screen has no timer
 * (blueprint 16.1): the time is read once when the operation starts and once when it ends. */
export function useNow(running: () => boolean): () => number {
  const [now, setNow] = createSignal(Date.now());
  createEffect(() => {
    setNow(Date.now());
    if (running()) {
      const timer = setInterval(() => setNow(Date.now()), NOW_TICK_MS);
      onCleanup(() => clearInterval(timer));
    }
  });
  return now;
}
