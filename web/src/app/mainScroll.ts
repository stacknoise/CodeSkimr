import { createEffect, on, onCleanup } from "solid-js";
import { scanRuns } from "../features/scan/events";
import { activeProject } from "../shared/project/active";
import { saveWhenScrollIdle } from "../shared/navigation/scrollSave";
import {
  peekView,
  readScrolls,
  restoreScrolls,
  viewIfCurrent,
  writeView,
  type Scrolls,
} from "../shared/navigation/screenState";
import { MAIN_SCROLL_NAME } from "./consts";
import { currentPath, onBeforeNavigate } from "./router";

/** Keeps the scroll position of the main area in the entry of the history and puts it back when
 * the user comes back to the entry (ADR 0157). The generation is the number of scans this page has
 * seen: after a scan the old position may point at rows that are gone, so it is not restored. */
export function keepMainScroll(main: () => HTMLElement | undefined): void {
  let stop = () => {};
  const generation = () => scanRuns().length;
  const save = () => {
    const box = main();
    if (box !== undefined) {
      const data: Scrolls = readScrolls(box, [MAIN_SCROLL_NAME]);
      writeView<Scrolls>(MAIN_SCROLL_NAME, {
        project: activeProject() ?? 0,
        generation: generation(),
        data,
      });
    }
  };
  createEffect(
    on(currentPath, () => {
      const box = main();
      const wanted = viewIfCurrent(
        peekView<Scrolls>(MAIN_SCROLL_NAME),
        activeProject() ?? 0,
        generation(),
      );
      stop();
      if (box !== undefined && wanted !== null) {
        stop = restoreScrolls(box, wanted);
      }
    }),
  );
  saveWhenScrollIdle(save, main);
  onCleanup(onBeforeNavigate(save));
  onCleanup(() => {
    stop();
  });
}
