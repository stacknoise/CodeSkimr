import { codeText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import {
  failedTodo,
  NO_PROJECT_FILE_TEXT,
  ORIGIN_TEXT,
  OUTCOME,
  outcomeCounts,
  reasonKey,
  SKIP_REASON,
  SKIP_TODO,
  failedWorkspaces,
  isOlderThanScan,
  staleFiles,
  type LanguageReport,
  type ScanReport,
} from "../../shared/project/report";
import { CHIP_SEPARATOR, MS_PER_SECOND } from "./consts";
import { languageName, stamp } from "./format";

/** "Stage 1 (browser)" or "Stage 2 (terminal)": which level the last scan reached and who asked. */
export function lastScanLine(report: ScanReport): string {
  return t(I18N_KEYS.PROJECTS_REPORT_LINE, {
    level: report.last_scan.level,
    origin: t(ORIGIN_TEXT[report.last_scan.origin]),
  });
}

/** What the second pass did in numbers, and what is wrong with it: the lines under the last scan
 * in the project table. Empty if no second pass is stored. */
export function level2Summary(report: ScanReport): string[] {
  const second = report.level2;
  if (second === null) {
    return [];
  }
  const counts = outcomeCounts(second);
  const lines = [t(I18N_KEYS.PROJECTS_REPORT_COUNTS, counts)];
  const stale = staleFiles(second);
  if (stale > 0) {
    lines.push(t(I18N_KEYS.PROJECTS_REPORT_STALE, { count: stale }));
  }
  const failed = failedWorkspaces(second);
  if (failed > 0) {
    lines.push(t(I18N_KEYS.PROJECTS_REPORT_FAILED_WORKSPACES, { count: failed }));
  }
  for (const line of second.languages) {
    if (line.outcome === OUTCOME.failed && line.code) {
      lines.push(t(I18N_KEYS.PROJECTS_REPORT_FAILED_CODE, { code: line.code }));
    }
  }
  return lines;
}

/** What the person can press next to a language of the report. */
export const REPORT_ACTION = { rescan: "rescan", tools: "tools" } as const;

/** One language of the report as the screen shows it: what happened, what to do, and the button. */
export interface ReportRow {
  language: string;
  /** The text of the reason or of the error. */
  text: string;
  /** The error code of a failed language. */
  code: string | null;
  /** The sentence "What to do". */
  todo: string;
  action: (typeof REPORT_ACTION)[keyof typeof REPORT_ACTION];
}

function skippedText(line: LanguageReport): string {
  const key =
    line.reason === SKIP_REASON.noProjectFile
      ? (NO_PROJECT_FILE_TEXT[line.language] ?? reasonKey(line.reason))
      : reasonKey(line.reason);
  return key === null ? (line.reason ?? "") : t(key);
}

/** The row of a language that failed or was skipped. */
export function reportRow(line: LanguageReport): ReportRow {
  const language = languageName(line.language);
  if (line.outcome === OUTCOME.failed) {
    const code = line.code ?? "";
    const todo = failedTodo(code, line.language);
    return {
      language,
      text: codeText(code),
      code,
      todo: t(I18N_KEYS.PROJECTS_REPORT_TODO, { text: t(todo) }),
      action: REPORT_ACTION.rescan,
    };
  }
  const todo = SKIP_TODO[line.reason ?? ""] ?? I18N_KEYS.PROJECTS_REPORT_TODO_RETRY;
  return {
    language,
    text: skippedText(line),
    code: null,
    todo: t(I18N_KEYS.PROJECTS_REPORT_TODO, { text: t(todo) }),
    action:
      line.reason === SKIP_REASON.toolsUnavailable ? REPORT_ACTION.tools : REPORT_ACTION.rescan,
  };
}

/** The first part of the chip: the files that level 2 checked. A run that was successful but
 * checked no file (a configuration file of the indexer probably covers none of the files of the language, for
 * example a `tsconfig.json` without `allowJs` for JavaScript) says so instead of a bare 0. */
function chipText(language: string, files: number, stale: number): string {
  if (files === 0 && stale === 0) {
    return t(I18N_KEYS.PROJECTS_REPORT_CHIP_NONE, { language });
  }
  return stale > 0
    ? t(I18N_KEYS.PROJECTS_REPORT_CHIP_STALE, { language, files, stale })
    : t(I18N_KEYS.PROJECTS_REPORT_CHIP, { language, files });
}

/** The chip of a checked language. With `older` (the time of the newest scan in seconds and the
 * language of the screen) it says when a result comes from a run before that scan. */
export function checkedChip(
  line: LanguageReport,
  older?: { scanAt: number; language: string },
): string {
  const language = languageName(line.language);
  const files = line.files ?? 0;
  const stale = line.stale ?? 0;
  const chip = chipText(language, files, stale);
  const failed = line.failed_workspaces ?? 0;
  const parts = [chip];
  if (failed > 0) {
    parts.push(t(I18N_KEYS.PROJECTS_REPORT_CHIP_FAILED_WORKSPACES, { count: failed }));
  }
  if (older !== undefined && line.at != null && isOlderThanScan(line, older.scanAt)) {
    const time = stamp(line.at * MS_PER_SECOND, older.language);
    parts.push(t(I18N_KEYS.PROJECTS_REPORT_CHIP_OLDER, { time }));
  }
  return parts.join(CHIP_SEPARATOR);
}
