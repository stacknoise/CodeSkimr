import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import {
  COMMAND_DRIFT,
  GROUPING_DEFAULT,
  MARKERS_DEFAULT,
  WINDOW_ALL,
  WINDOW_DEFAULT,
  type WindowChoice,
} from "./consts";
import type { DriftReport, Grouping, MarkerChoice } from "./types";

const [report, setReport] = createSignal<DriftReport | null>(null);
const [failure, setFailure] = createSignal<{ code: ErrorCode | null } | null>(null);
const [span, setSpan] = createSignal<WindowChoice>(WINDOW_DEFAULT);
const [grouping, setGrouping] = createSignal<Grouping>(GROUPING_DEFAULT);
const [markers, setMarkers] = createSignal<MarkerChoice>(MARKERS_DEFAULT);
const [apart, setApart] = createSignal(true);
/** Counts the loads, so that a slow answer that is no longer wanted is dropped. */
let latest = 0;

/** The drift that was read last, `null` until the first answer. */
export const driftReport = report;
/** What went wrong with the last read, `null` if nothing. */
export const driftFailure = failure;
export const driftWindow = span;
export const setDriftWindow = setSpan;
export const driftGrouping = grouping;
export const setDriftGrouping = setGrouping;
export const driftMarkers = markers;
export const setDriftMarkers = setMarkers;
/** Whether the old burdens are drawn as a line of their own. */
export const driftApart = apart;
export const setDriftApart = setApart;

/** The input of the command for the choices made. */
export function driftInput(project: number): Record<string, unknown> {
  return {
    project,
    grouping: grouping(),
    ...(span() === WINDOW_ALL ? {} : { window_days: Number(span()) }),
  };
}

/** Reads the drift of a project with the choices made; a failure keeps its code for the box. */
export async function loadDrift(project: number, quiet = false): Promise<void> {
  latest += 1;
  const mine = latest;
  try {
    const loaded = await runCommand<DriftReport>(COMMAND_DRIFT, driftInput(project));
    if (mine === latest) {
      setReport(loaded);
      setFailure(null);
    }
  } catch (error) {
    if (mine === latest && !quiet) {
      setFailure({ code: error instanceof ApiError ? error.code : null });
    }
  }
}

/** Forgets what was read, when the screen is left. */
export function resetDrift(): void {
  latest += 1;
  setReport(null);
  setFailure(null);
}
