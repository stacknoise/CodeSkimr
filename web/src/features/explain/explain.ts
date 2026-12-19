import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { readSetting, writeSetting } from "../../shared/settings/storage";
import { failed, type Failure } from "../explorer/failure";
import {
  CHOOSABLE_VIEWS,
  COMMAND,
  FLOW_OFF_CODE,
  MODE_CODE,
  PART,
  type Part,
  VIEW_STORAGE_KEY,
  type View,
  VIEW,
} from "./consts";
import type { ExplainAnswer } from "./types";

const [part, setPart] = createSignal<Part>(PART.source);
const [view, setView] = createSignal<View>(storedView());
const [answer, setAnswer] = createSignal<ExplainAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [node, setNode] = createSignal<number | null>(null);
const [choosing, setChoosing] = createSignal(false);
const [flowKind, setFlowKind] = createSignal(true);
const [open, setOpen] = createSignal<ReadonlySet<number>>(new Set<number>());

/** The view the user chose last, if it can be chosen now; the flow diagram if there is none. */
function storedView(): View {
  const stored = readSetting(VIEW_STORAGE_KEY);
  return CHOOSABLE_VIEWS.find((known) => known === stored) ?? VIEW.flow;
}

/** Counts the reads started; the answer of an earlier one is dropped. */
let sequence = 0;

/** Which part of a callable member the pane shows: its source or its explanation. */
export const shownPart = part;
export const showPart = setPart;
/** The view of the explanation; only the flow diagram exists so far (ADR 0158). */
export const explainView = view;
/** Takes the view and keeps it for the next visit, in this browser. */
export function chooseView(next: View): void {
  setView(next);
  writeSetting(VIEW_STORAGE_KEY, next);
}
/** The answer for the shown symbol, `null` while there is none. */
export const explanation = answer;
/** Drops the answer, so that the next symbol starts without one. */
export function clearExplanation(): void {
  setAnswer(null);
}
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

/** The answer for a symbol: with its flow diagram, or, for a language that has none (XPL-202), the
 * code alone, which the AI explanation needs just the same. */
async function readAnswer(
  project: number,
  symbol: number,
  hasFlow: boolean,
): Promise<ExplainAnswer> {
  if (!hasFlow) {
    return runCommand<ExplainAnswer>(COMMAND.explain, { project, symbol, mode: MODE_CODE });
  }
  try {
    return await runCommand<ExplainAnswer>(COMMAND.explain, { project, symbol });
  } catch (error) {
    if (failed(error).code !== FLOW_OFF_CODE) {
      throw error;
    }
    return runCommand<ExplainAnswer>(COMMAND.explain, { project, symbol, mode: MODE_CODE });
  }
}

/** Whether the flow diagram exists for the shown symbol; it does not while no answer is there. */
export function flowOff(): boolean {
  return !flowKind() || answer()?.mode === MODE_CODE;
}

/** Whether the flow diagram is off because of the kind of the symbol (a type, a declaration), not
 * because of its language. It holds before the answer is there, and when there is none. */
export const flowOffForKind = () => !flowKind();

/** Reads the explanation of a symbol; an earlier read that is still running is dropped. */
export async function loadExplanation(
  project: number,
  symbol: number,
  hasFlow = true,
): Promise<void> {
  sequence += 1;
  const mine = sequence;
  setFlowKind(hasFlow);
  setBusy(true);
  setFailure(null);
  setNode(null);
  setOpen(new Set<number>());
  try {
    const read = await readAnswer(project, symbol, hasFlow);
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
