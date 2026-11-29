import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { OUTCOME } from "../../shared/project/report";
import { TONE } from "../../shared/ui/consts";
import type { PillTone } from "../../shared/ui/Pill";
import { ORIGIN_BROWSER } from "../scan/consts";
import { LEVEL2_START } from "./consts";
import { languageName } from "./format";
import { interruptedNow, removingNow } from "./removing";
import { level2RunOf, level2StartOf } from "./level2run";
import { toolsOf } from "./projects";
import { problemsOf } from "./tools";
import type { ProjectRow } from "./types";

/** What a project is doing or lacks, in words and in a tone. The tone is never the only sign. */
export interface RowState {
  text: string;
  tone: PillTone;
}

/** The languages for which stage 2 failed in its last run, and the code of the first failure. */
export function level2Failure(row: ProjectRow): { languages: string[]; code: string } | null {
  const failed = row.report?.level2?.languages.filter((line) => line.outcome === OUTCOME.failed);
  if (failed === undefined || failed.length === 0) {
    return null;
  }
  return {
    languages: failed.map((line) => languageName(line.language)),
    code: failed[0]?.code ?? "",
  };
}

function removalState(row: ProjectRow): RowState | null {
  if (interruptedNow(row)) {
    return { text: t(I18N_KEYS.PROJECTS_REMOVAL_INTERRUPTED), tone: TONE.bad };
  }
  return removingNow(row) ? { text: t(I18N_KEYS.PROJECTS_REMOVING), tone: TONE.warn } : null;
}

const RUNNING_ELSEWHERE: Record<string, MessageKey> = {
  terminal: I18N_KEYS.PROJECTS_STATUS_RUNNING_TERMINAL,
  watch: I18N_KEYS.PROJECTS_STATUS_RUNNING_WATCH,
  mcp: I18N_KEYS.PROJECTS_STATUS_RUNNING_MCP,
};

/** The scan of this program is past stage 1 and only stage 2 keeps the project busy: the event
 * stream told of a pass, or this tab's own scan returned with the answer that stage 2 started. */
export function inStage2(row: ProjectRow, scanning: boolean): boolean {
  return (
    row.running &&
    row.running_in === ORIGIN_BROWSER &&
    (level2RunOf(row.id) !== null ||
      (!scanning && level2StartOf(row.id)?.state === LEVEL2_START.started))
  );
}

/** The words of a running scan: where it runs, if it runs in another program (ADR 0120). */
function runningText(row: ProjectRow, scanning: boolean): MessageKey {
  if (inStage2(row, scanning)) {
    return I18N_KEYS.PROJECTS_STATUS_RUNNING_LEVEL2;
  }
  return RUNNING_ELSEWHERE[row.running_in ?? ""] ?? I18N_KEYS.PROJECTS_STATUS_RUNNING;
}

/** The one state of a project: removal, scan running, a failed stage 2, missing tools, never
 * scanned, or current. */
export function stateOf(row: ProjectRow, scanning: boolean): RowState {
  const removal = removalState(row);
  if (removal !== null) {
    return removal;
  }
  if (row.running || scanning) {
    return { text: t(runningText(row, scanning)), tone: TONE.accent };
  }
  if (level2Failure(row) !== null) {
    return { text: t(I18N_KEYS.PROJECTS_STATE_LEVEL2_FAILED), tone: TONE.bad };
  }
  const missing = problemsOf(toolsOf(row)).length;
  if (missing > 0) {
    return { text: t(I18N_KEYS.PROJECTS_TOOLS_MISSING_COUNT, { count: missing }), tone: TONE.warn };
  }
  return row.scan === null
    ? { text: t(I18N_KEYS.PROJECTS_STATUS_UNSCANNED), tone: TONE.neutral }
    : { text: t(I18N_KEYS.PROJECTS_STATUS_CURRENT), tone: TONE.good };
}
