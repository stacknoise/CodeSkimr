import { createSignal } from "solid-js";
import type { TypeFocus } from "../../shared/navigation/navigation";
import { activeProject } from "../../shared/project/active";
import { openPlaceInExplorer } from "../usages/usages";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import type { FrameMap } from "./frameLayout";
import { loadFrames } from "./frameLoad";
import { COMMAND, DEFAULT_DEPTH, SHOW, TRAIL_LIMIT, type Show } from "./consts";
import type { SequenceAnswer } from "./types";

const [backOffered, setBackOffered] = createSignal(true);
/** Whether the screens offer the way back over the jumps of the sequence. */
export const backIsOffered = backOffered;
/** Takes the way back away where no jump can ever happen, such as in an export page. */
export function withdrawBack(): void {
  setBackOffered(false);
}

const [answer, setAnswer] = createSignal<SequenceAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [depth, setDepth] = createSignal(DEFAULT_DEPTH);
const [show, setShow] = createSignal<Show>(SHOW.all);
const [frames, setFrames] = createSignal<FrameMap>(new Map());
const [picked, setPicked] = createSignal<number | null>(null);
/** Counts the reads, so that the answer of an earlier one is dropped. */
let latest = 0;

/** The answer for the symbol that is shown; `null` while there is none. */
export const sequenceAnswer = answer;
export const sequenceBusy = busy;
export const sequenceFailure = failure;
/** How many steps deep the diagram goes, and which calls it shows. */
export const sequenceDepth = depth;
export const setSequenceDepth = setDepth;
export const sequenceShow = show;
export const setSequenceShow = setShow;
/** The frames of loops and branches, by the function they belong to; empty until they are read. */
export const sequenceFrames = frames;
/** The number of the selected call, `null` for none. */
export const pickedCall = picked;
export const pickCall = setPicked;

/** Reads the calls of a symbol. */
export async function loadSequence(project: number, symbol: number): Promise<void> {
  const mine = ++latest;
  setBusy(true);
  setFailure(null);
  setPicked(null);
  try {
    const read = await runCommand<SequenceAnswer>(COMMAND, { project, symbol, depth: depth() });
    if (mine === latest) {
      setAnswer(read);
      setFrames(new Map());
      const found = await loadFrames(project, read);
      if (mine === latest) {
        setFrames(found);
      }
    }
  } catch (error) {
    if (mine === latest) {
      setAnswer(null);
      setFailure(failed(error));
    }
  } finally {
    if (mine === latest) {
      setBusy(false);
    }
  }
}

interface Left {
  project: number;
  place: TypeFocus;
}

const [trail, setTrail] = createSignal<Left[]>([]);

function lastLeft(): Left | undefined {
  const all = trail();
  return all[all.length - 1];
}

/** Whether there is a place to go back to in this project. */
export function canGoBack(): boolean {
  const project = activeProject();
  return lastLeft()?.project === project;
}

/** Remembers the place of the explorer that a jump from the sequence leaves. */
export function rememberLeft(place: TypeFocus | null): void {
  const project = activeProject();
  if (place === null || project === null) {
    return;
  }
  setTrail((old) =>
    [...old.filter((left) => left.project === project), { project, place }].slice(-TRAIL_LIMIT),
  );
}

/** Goes back one level: shows the place that the last jump left, and forgets it. */
export function goBack(): void {
  const project = activeProject();
  const last = lastLeft();
  if (last === undefined || last.project !== project) {
    return;
  }
  setTrail((old) => old.slice(0, old.length - 1));
  openPlaceInExplorer(last.place);
}
