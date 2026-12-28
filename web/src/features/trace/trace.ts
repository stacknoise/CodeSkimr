import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import type { SourceInfo } from "../explorer/types";
import type { SnapshotListAnswer } from "../scan/types";
import { COMMAND, LANGUAGE, type TraceLanguage } from "./consts";
import { originOf, symbolOf } from "./frames";
import type { TraceFrame, TraceReport } from "./types";

/** The module keeps what the user pasted and what was found while the screen is open. The text is
 * foreign input that may hold names of a private project: it is never stored, never written to the
 * address and forgotten when the screen is left (ADR 0311). */
const [text, setText] = createSignal("");
const [language, setLanguage] = createSignal<TraceLanguage>(LANGUAGE.auto);
const [snapshot, setSnapshot] = createSignal<number | null>(null);
const [snapshots, setSnapshots] = createSignal<SnapshotListAnswer["snapshots"]>([]);
const [report, setReport] = createSignal<TraceReport | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [selected, setSelected] = createSignal<number | null>(null);
const [chosen, setChosen] = createSignal<number | null>(null);
const [source, setSource] = createSignal<SourceInfo | null>(null);
const [sourceFailed, setSourceFailed] = createSignal(false);
const [reading, setReading] = createSignal(false);

/** Counts the questions and the code reads started; an answer of an earlier one is dropped. */
let asked = 0;
let read = 0;

export const traceText = text;
export const setTraceText = setText;
export const traceLanguage = language;
export const setTraceLanguage = setLanguage;
/** The snapshot to map onto; `null` is the newest scan. */
export const traceSnapshot = snapshot;
export const setTraceSnapshot = setSnapshot;
/** The snapshots of the open project, newest first. */
export const traceSnapshots = snapshots;
export const traceReport = report;
export const tracing = busy;
export const traceFailure = failure;
/** The index (in the report) of the frame whose code is shown. */
export const selectedFrame = selected;
/** The candidate chosen for a frame that has several. */
export const chosenCandidate = chosen;
export const traceSource = source;
export const traceSourceFailed = sourceFailed;
export const readingSource = reading;

/** The frame that is selected, `null` while there is none. */
export function currentFrame(): TraceFrame | null {
  const index = selected();
  return report()?.frames.find((frame) => frame.index === index) ?? null;
}

/** Reads the code of the symbol the selected frame shows, if it shows one. */
async function readSource(project: number): Promise<void> {
  const frame = currentFrame();
  const symbol = frame === null ? null : symbolOf(frame, chosen());
  const mine = ++read;
  setSource(null);
  setSourceFailed(false);
  if (symbol === null) {
    setReading(false);
    return;
  }
  setReading(true);
  try {
    const info = await runCommand<SourceInfo>(COMMAND.source, { project, symbol: symbol.id });
    if (mine === read) {
      setSource(info);
    }
  } catch {
    if (mine === read) {
      setSourceFailed(true);
    }
  } finally {
    if (mine === read) {
      setReading(false);
    }
  }
}

/** Shows the code of a frame of the report. */
export function selectFrame(project: number, index: number): void {
  setSelected(index);
  setChosen(null);
  void readSource(project);
}

/** Takes one of the symbols that fit a frame and shows its code. */
export function chooseCandidate(project: number, symbol: number): void {
  setChosen(symbol);
  void readSource(project);
}

/** Reads the snapshots of the project for the choice of the version. */
export async function loadSnapshots(project: number): Promise<void> {
  try {
    const answer = await runCommand<SnapshotListAnswer>(COMMAND.snapshots, { project });
    setSnapshots([...answer.snapshots].sort((a, b) => b.created - a.created));
  } catch {
    setSnapshots([]);
  }
}

/** Maps the pasted text onto the snapshot; the origin of the error is selected. */
export async function runTrace(project: number): Promise<void> {
  const mine = ++asked;
  setBusy(true);
  setFailure(null);
  setReport(null);
  setSource(null);
  try {
    const wanted = snapshot();
    const answer = await runCommand<TraceReport>(COMMAND.trace, {
      project,
      text: text(),
      ...(language() === LANGUAGE.auto ? {} : { language: language() }),
      ...(wanted === null ? {} : { snapshot: wanted }),
    });
    if (mine !== asked) {
      return;
    }
    setReport(answer);
    const origin = originOf(answer.frames) ?? answer.frames[0];
    if (origin !== undefined) {
      selectFrame(project, origin.index);
    }
  } catch (error) {
    if (mine === asked) {
      setFailure(failed(error));
    }
  } finally {
    if (mine === asked) {
      setBusy(false);
    }
  }
}

/** Goes back to the input, keeping the text. */
export function showInput(): void {
  asked += 1;
  read += 1;
  setReport(null);
  setSource(null);
  setFailure(null);
  setSelected(null);
  setBusy(false);
}

/** Forgets everything: the text, the answer and the choices. Called when the screen is left. */
export function forgetTrace(): void {
  showInput();
  setText("");
  setLanguage(LANGUAGE.auto);
  setSnapshot(null);
  setSnapshots([]);
  setChosen(null);
}
