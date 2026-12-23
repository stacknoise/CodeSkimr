import { createEffect, on, onCleanup } from "solid-js";
import { dataVersion } from "./dataVersion";
import { MODAL_SELECTOR } from "./consts";

/** Whether a dialog is open. */
function modalOpen(): boolean {
  return document.querySelector(MODAL_SELECTOR) !== null;
}

/** Runs `read` for the open project each time its data changed (ADR 0275). While a dialog is open
 * the screen behind it stays as it is; the read is made when the dialog closes. The caller shows
 * the result without moving anything the user looks at. */
export function useLiveRefresh(
  project: () => number | null,
  read: (project: number) => void | Promise<void>,
): void {
  let waiting: MutationObserver | null = null;
  const stopWaiting = () => {
    waiting?.disconnect();
    waiting = null;
  };
  const run = (id: number) => {
    if (!modalOpen()) {
      stopWaiting();
      void read(id);
    } else if (waiting === null) {
      waiting = new MutationObserver(() => run(id));
      waiting.observe(document.body, { childList: true, subtree: true });
    }
  };
  createEffect(
    on(
      () => {
        const id = project();
        return id === null ? null : ([id, dataVersion(id)] as const);
      },
      (now, before) => {
        if (now !== null && before !== undefined && before !== null && now[1] !== before[1]) {
          stopWaiting();
          run(now[0]);
        }
      },
    ),
  );
  onCleanup(stopWaiting);
}
