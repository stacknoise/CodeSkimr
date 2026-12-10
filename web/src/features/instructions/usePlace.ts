import { createResource } from "solid-js";
import { readPlace } from "./place";
import { instructions } from "./store";
import type { PlaceAsk, PlaceOut } from "./types";

/** What was read for one place, with the place so that an answer for another one is never shown. */
interface Read {
  key: string;
  /** What was read; `null` if the read failed. */
  out: PlaceOut | null;
}

/** What the panel needs of a read: the answer for the shown place, and why there is none. */
export interface PlaceRead {
  /** The answer for the place that is shown now; `undefined` while it is read. */
  answer: () => PlaceOut | undefined;
  /** Whether the last read failed. */
  failed: () => boolean;
}

/** Reads what applies to the place, and again after the list of instructions changed (a save, a
 * deletion, a decision). */
export function usePlace(project: () => number, place: () => PlaceAsk): PlaceRead {
  const [read] = createResource(
    () => ({ project: project(), place: place(), changes: instructions() }),
    async (source): Promise<Read> => {
      const key = JSON.stringify(source.place);
      try {
        return { key, out: await readPlace(source.project, source.place) };
      } catch {
        return { key, out: null };
      }
    },
  );
  const latest = (): Read | undefined => {
    const found = read.latest;
    return found !== undefined && found.key === JSON.stringify(place()) ? found : undefined;
  };
  return {
    answer: () => latest()?.out ?? undefined,
    failed: () => latest()?.out === null,
  };
}
