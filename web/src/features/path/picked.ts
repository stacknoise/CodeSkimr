import { createEffect, createSignal, on } from "solid-js";
import type { CallOut } from "../sequence/types";
import { asSequence } from "./model";
import type { PathAnswer, RouteOut } from "./types";

/** The step of the chosen path that is selected in a diagram (by its number), and the calls of the
 * path for the panel below; the selection is dropped when another path is chosen. */
export function usePickedStep(route: () => RouteOut, answer: () => PathAnswer) {
  const [picked, setPicked] = createSignal<number | null>(null);
  const calls = (): CallOut[] => asSequence(route(), answer()).calls;
  createEffect(on(route, () => setPicked(null)));
  return { picked, setPicked, calls };
}
