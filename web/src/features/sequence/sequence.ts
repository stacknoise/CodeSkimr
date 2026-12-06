import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, DEFAULT_DEPTH, SHOW, type Show } from "./consts";
import type { SequenceAnswer } from "./types";

const [answer, setAnswer] = createSignal<SequenceAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [depth, setDepth] = createSignal(DEFAULT_DEPTH);
const [show, setShow] = createSignal<Show>(SHOW.all);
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
