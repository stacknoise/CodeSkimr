import { createEffect, on, onCleanup } from "solid-js";
import { onBeforeNavigate } from "../../app/router";
import { saveWhenScrollIdle } from "../../shared/navigation/scrollSave";
import { peekView, viewIfCurrent, writeView } from "../../shared/navigation/screenState";
import { writeMatrixLook } from "./address";
import { MATRIX_RESTORE_FRAMES, MATRIX_VIEW_NAME } from "./consts";
import { graphData } from "./graph";
import { cellAt, type MatrixCell, type MatrixModel } from "./matrix";

/** The scroll position of the grid. */
export interface Place {
  left: number;
  top: number;
}

/** What the matrix leaves in the entry of the history: the open folders, the selected cell and the
 * place of the grid (ADR 0157). The look of the matrix is in the query of the address. */
export interface MatrixView {
  open: string[];
  selected: { from: string; to: string } | null;
  place: Place;
}

/** The newest snapshot of the matrix drawn: a view written for another one is stale. */
function generation(): number {
  return graphData()?.snapshot ?? 0;
}

/** The view the entry of the history holds for this project, if no scan has made a newer
 * snapshot since: after a scan the cells it names may be gone. */
export function rememberedView(project: number): MatrixView | null {
  return viewIfCurrent(peekView<MatrixView>(MATRIX_VIEW_NAME), project, generation());
}

/** Selects the remembered cell once the matrix knows it; a cell that is gone is dropped. */
export function startSelection(
  model: () => MatrixModel,
  pick: (cell: MatrixCell | null) => void,
  wanted: { from: string; to: string } | null,
): void {
  const cell = wanted === null ? undefined : cellAt(model(), wanted.from, wanted.to);
  if (cell !== undefined) {
    pick(cell);
  }
}

/** Puts the grid back to `place`, trying for some frames because the grid appears after the answer
 * was read. Returns the function that stops the tries. */
export function restorePlace(area: () => HTMLElement | undefined, place: Place): () => void {
  let frames = 0;
  let handle = 0;
  const step = () => {
    const box = area();
    if (box !== undefined) {
      box.scrollTo({ left: place.left, top: place.top });
    }
    const done =
      box !== undefined && box.scrollLeft >= place.left - 1 && box.scrollTop >= place.top - 1;
    frames += 1;
    if (!done && frames < MATRIX_RESTORE_FRAMES) {
      handle = window.requestAnimationFrame(step);
    }
  };
  handle = window.requestAnimationFrame(step);
  return () => window.cancelAnimationFrame(handle);
}

/** What the matrix keeps while it is on the screen (ADR 0157). */
interface Kept {
  look: Parameters<typeof writeMatrixLook>[0];
  open: ReadonlySet<string>;
  selected: MatrixCell | null;
}

/** Keeps the look in the address and the view in the entry of the history, and puts the scroll
 * back. `area` is the scrolling box of the grid. */
export function keepMatrix(
  project: number,
  kept: () => Kept,
  area: () => HTMLElement | undefined,
  remembered: MatrixView | null,
): void {
  createEffect(() => writeMatrixLook(kept().look));
  const save = () => {
    const now = kept();
    const box = area();
    writeView<MatrixView>(MATRIX_VIEW_NAME, {
      project,
      generation: generation(),
      data: {
        open: [...now.open],
        selected: now.selected ? { from: now.selected.from, to: now.selected.to } : null,
        place: { left: box?.scrollLeft ?? 0, top: box?.scrollTop ?? 0 },
      },
    });
  };
  createEffect(
    on(
      () => [kept().open, kept().selected],
      () => save(),
      { defer: true },
    ),
  );
  saveWhenScrollIdle(save, area);
  onCleanup(onBeforeNavigate(save));
  const stop = remembered === null ? () => {} : restorePlace(area, remembered.place);
  onCleanup(stop);
}
