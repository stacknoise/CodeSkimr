import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, PART, type Part, type View, VIEW } from "./consts";
import type { ExplainAnswer } from "./types";

const [part, setPart] = createSignal<Part>(PART.source);
const [view, setView] = createSignal<View>(VIEW.flow);
const [answer, setAnswer] = createSignal<ExplainAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [node, setNode] = createSignal<number | null>(null);
const [choosing, setChoosing] = createSignal(false);
const [open, setOpen] = createSignal<ReadonlySet<number>>(new Set<number>());

/** Counts the reads started; the answer of an earlier one is dropped. */
let sequence = 0;

/** Which part of a callable member the pane shows: its source or its explanation. */
export const shownPart = part;
export const showPart = setPart;
/** The view of the explanation; only the flow diagram exists so far (ADR 0158). */
export const explainView = view;
export const chooseView = setView;
/** The answer for the shown symbol, `null` while there is none. */
export const explanation = answer;
/** Whether the answer is being read. */
export const explaining = busy;
/** Why the last read failed, `null` if it did not. */
export const explainFailure = failure;
/** The node of the diagram that is marked, `null` for none. */
export const markedNode = node;
export const markNode = setNode;
/** The nodes whose folded inner branch the user opened (ADR 0158); it starts folded again with
 * every other symbol. */
export const unfolded = open;
export function unfold(owner: number): void {
  setOpen((now) => new Set([...now, owner]));
}
/** Whether the dialog "Choose view" is open. */
export const choosingView = choosing;
export const setChoosingView = setChoosing;

/** Reads the explanation of a symbol; an earlier read that is still running is dropped. */
export async function loadExplanation(project: number, symbol: number): Promise<void> {
  sequence += 1;
  const mine = sequence;
  setBusy(true);
  setFailure(null);
  setNode(null);
  setOpen(new Set<number>());
  try {
    const read = await runCommand<ExplainAnswer>(COMMAND.explain, { project, symbol });
    if (mine === sequence) {
      setAnswer(read);
    }
  } catch (error) {
    if (mine === sequence) {
      setAnswer(null);
      setFailure(failed(error));
    }
  } finally {
    if (mine === sequence) {
      setBusy(false);
    }
  }
}
