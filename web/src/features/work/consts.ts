import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import type { Cause } from "./changes";

/** The commands of the area (crates/screens/src/work.rs). */
export const COMMAND = {
  list: "work.list",
  resume: "work.resume",
  drop: "work.drop",
  followSet: "work.follow_set",
  changes: "work.changes",
} as const;

/** What the page knows about the changes of its work. */
export const CHANGES = {
  loading: "loading",
  none: "none",
  failed: "failed",
  ready: "ready",
} as const;
export type ChangesStatus = (typeof CHANGES)[keyof typeof CHANGES];

/** The code of the server for a work that has no fork state or no newer state yet: nothing to compare. */
export const NO_COMPARISON_CODE = "CMP-201";

/** The phases a work has (`WorkPhase` in crates/domain/src/work.rs). */
export const PHASE = {
  plan: "plan",
  work: "work",
  review: "review",
  done: "done",
  dropped: "dropped",
} as const;

/** The kinds of source (`WorkKind`). */
export const KIND = { branch: "branch", folder: "folder" } as const;

/** How often the page of a work reads its changes anew, in milliseconds. */
export const PAGE_REFRESH_MS = 30_000;

/** The text of each group of the changes of a work. */
export const CAUSE_TEXT: Record<Cause, MessageKey> = {
  added: I18N_KEYS.WORK_PAGE_CAUSE_ADDED,
  changed: I18N_KEYS.WORK_PAGE_CAUSE_CHANGED,
  removed: I18N_KEYS.WORK_PAGE_CAUSE_REMOVED,
  moved: I18N_KEYS.WORK_PAGE_CAUSE_MOVED,
};

/** How often the open screen reads the list anew, in milliseconds. */
export const REFRESH_MS = 30_000;

/** The filter tabs above the list. */
export const FILTER = { all: "all", running: "running", ended: "ended" } as const;
export type Filter = (typeof FILTER)[keyof typeof FILTER];

/** The text and the tone of a phase. */
export const PHASE_LOOK: Record<string, { text: MessageKey; tone: string }> = {
  [PHASE.plan]: { text: I18N_KEYS.WORK_PHASE_PLAN, tone: TONE.accent },
  [PHASE.work]: { text: I18N_KEYS.WORK_PHASE_WORK, tone: TONE.neutral },
  [PHASE.review]: { text: I18N_KEYS.WORK_PHASE_REVIEW, tone: TONE.warn },
  [PHASE.done]: { text: I18N_KEYS.WORK_PHASE_DONE, tone: TONE.good },
  [PHASE.dropped]: { text: I18N_KEYS.WORK_PHASE_DROPPED, tone: TONE.neutral },
};

/** The text of a kind of source. */
export const KIND_TEXT: Record<string, MessageKey> = {
  [KIND.branch]: I18N_KEYS.WORK_SOURCE_BRANCH,
  [KIND.folder]: I18N_KEYS.WORK_SOURCE_FOLDER,
};

/** The table of the works: its name in the storage and its columns. */
export const TABLE_KEY = "work-list";
export const COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "name", label: I18N_KEYS.WORK_COL_WORK },
  { id: "kind", label: I18N_KEYS.WORK_COL_SOURCE },
  { id: "phase", label: I18N_KEYS.WORK_COL_PHASE },
  { id: "updated", label: I18N_KEYS.WORK_COL_STATE },
];
/** The table of the changes of a work, with its columns. */
export const CHANGES_TABLE_KEY = "work-changes";
export const CHANGES_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "cause", label: I18N_KEYS.WORK_PAGE_COL_CHANGE },
  { id: "name", label: I18N_KEYS.WORK_PAGE_COL_SYMBOL },
  { id: "kind", label: I18N_KEYS.WORK_PAGE_COL_KIND },
  { id: "path", label: I18N_KEYS.WORK_PAGE_COL_FILE },
];
/** The part of the address that holds the sort of the table (ADR 0157). */
export const SORT_KEY = "sort";
