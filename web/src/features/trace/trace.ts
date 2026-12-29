import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import type { SourceInfo } from "../explorer/types";
import type { SnapshotListAnswer } from "../scan/types";
import {
  CALLS_IN_FLIGHT,
  COMMAND,
  LANGUAGE,
  MIN_CANDIDATES,
  PRESELECT_LIMIT,
  type TraceLanguage,
} from "./consts";
import { settledLimited } from "./limited";
import { forgetDiagram, loadLayers } from "./diagramState";
import { callerIds, readAuthor, readContext, valueOf, type FrameContext } from "./context";
import { callerOf, originOf, symbolOf } from "./frames";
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
const [context, setContext] = createSignal<FrameContext | null>(null);
const [author, setAuthor] = createSignal<string | null>(null);
const [calledBy, setCalledBy] = createSignal<number | null>(null);

/** Counts the questions and the code reads started; an answer of an earlier one is dropped. */
let asked = 0;
let read = 0;
let looked = 0;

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
/** What the scan, the tests and the history say about the shown symbol. */
export const frameContext = context;
/** The main author of the shown symbol, once the blame is ready. */
export const frameAuthor = author;
/** The candidate that the caller of the frame uses, if the caller picked one out. */
export const callerChoice = calledBy;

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

/** Reads the facts about the shown symbol; they appear row by row, the author last. */
async function readFacts(project: number): Promise<void> {
  const frame = currentFrame();
  const symbol = frame === null ? null : symbolOf(frame, chosen());
  const mine = ++looked;
  setContext(null);
  setAuthor(null);
  if (symbol === null) {
    return;
  }
  const facts = await readContext(project, symbol);
  if (mine !== looked) {
    return;
  }
  setContext(facts);
  const who = await readAuthor(project, symbol);
  if (mine === looked) {
    setAuthor(who);
  }
}

/** Takes the candidate that the caller of the frame uses, if exactly one of them is used there. */
async function preselect(project: number, frame: TraceFrame): Promise<void> {
  const caller = callerOf(report()?.frames ?? [], frame);
  const count = frame.candidates.length;
  if (count < MIN_CANDIDATES || count > PRESELECT_LIMIT || caller?.symbol == null) {
    return;
  }
  const mine = looked;
  const callerId = caller.symbol.id;
  const used = await settledLimited(frame.candidates, CALLS_IN_FLIGHT, async (candidate) =>
    (await callerIds(project, candidate.id)).has(callerId),
  );
  const hits = frame.candidates.filter((_, at) => {
    const found = used[at];
    return found !== undefined && valueOf(found) === true;
  });
  const only = hits.length === 1 ? hits[0] : undefined;
  if (only !== undefined && mine === looked && chosen() === null && selected() === frame.index) {
    setCalledBy(only.id);
    chooseCandidate(project, only.id);
  }
}

/** Shows the code of a frame of the report. */
export function selectFrame(project: number, index: number): void {
  setSelected(index);
  setChosen(null);
  setCalledBy(null);
  void readSource(project);
  void readFacts(project);
  const frame = currentFrame();
  if (frame !== null) {
    void preselect(project, frame);
  }
}

/** Takes one of the symbols that fit a frame and shows its code. */
export function chooseCandidate(project: number, symbol: number): void {
  setChosen(symbol);
  void readSource(project);
  void readFacts(project);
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
    void loadLayers(project, answer.frames);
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
  looked += 1;
  forgetDiagram();
  setContext(null);
  setAuthor(null);
  setCalledBy(null);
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
