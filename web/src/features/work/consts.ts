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
  task: "work.task",
  seen: "work.seen",
  since: "work.since",
  review: "work.review",
  states: "work.states",
  plan: "work.plan",
  planDecide: "work.plan_decide",
  setState: "review.set_state",
  object: "review.object",
  withdraw: "review.withdraw",
  copy: "review.copy",
} as const;

/** What the page knows about the changes of its work. */
export const CHANGES = {
  loading: "loading",
  note: "note",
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
export const FILTER = {
  all: "all",
  waiting: "waiting",
  running: "running",
  ended: "ended",
} as const;

/** What a work without a review counts as in the sort by open items: below every review. */
export const NO_REVIEW_RANK = -1;

/** What a work without a count of what stands out counts as in the sort: below every count. */
export const NO_NOTABLE_RANK = -1;

/** The entry of the source filter that lets every source through. */
export const SOURCE_ALL = "all";

/** The id of the title of the dialog that asks before a work is dropped. */
export const DROP_DIALOG_TITLE_ID = "work-drop-title";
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
  { id: "review", label: I18N_KEYS.WORK_COL_REVIEW },
  { id: "notable", label: I18N_KEYS.WORK_COL_NOTABLE },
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

/** The table of the states of a work, with its columns. */
export const HISTORY_TABLE_KEY = "work-history";
export const HISTORY_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "scanned", label: I18N_KEYS.WORK_HISTORY_COL_SCANNED },
  { id: "commit", label: I18N_KEYS.WORK_HISTORY_COL_COMMIT },
  { id: "symbols", label: I18N_KEYS.WORK_HISTORY_COL_SYMBOLS },
  { id: "files", label: I18N_KEYS.WORK_HISTORY_COL_FILES },
];
/** How many characters of a commit the table shows. */
export const COMMIT_SHOWN = 8;

/** The tabs of the page of a work. */
export const TAB = {
  task: "task",
  changes: "changes",
  review: "review",
  history: "history",
  plan: "plan",
} as const;
export type Tab = (typeof TAB)[keyof typeof TAB];
/** The prefix of the ids of the tab buttons. */
export const TAB_ID_PREFIX = "work-tab-";

/** What the tab "Task" knows about the task of its work. */
export const TASK = { loading: "loading", failed: "failed", ready: "ready" } as const;
export type TaskStatus = (typeof TASK)[keyof typeof TASK];

/** What reading the task file gave (`file` of `work.task`). */
export const FILE_STATE = {
  read: "read",
  missing: "missing",
  tooLarge: "too_large",
  unavailable: "unavailable",
  skipped: "skipped",
} as const;

/** The text of each source of a task. */
export const TASK_SOURCE_TEXT: Record<string, MessageKey> = {
  file: I18N_KEYS.WORK_TASK_SOURCE_FILE,
  person: I18N_KEYS.WORK_TASK_SOURCE_PERSON,
  agent: I18N_KEYS.WORK_TASK_SOURCE_AGENT,
};

/** The note for a task that is not there, by what reading the file gave. */
export const FILE_STATE_NOTE: Record<string, MessageKey> = {
  [FILE_STATE.missing]: I18N_KEYS.WORK_TASK_MISSING,
  [FILE_STATE.tooLarge]: I18N_KEYS.WORK_TASK_TOO_LARGE,
  [FILE_STATE.unavailable]: I18N_KEYS.WORK_TASK_UNAVAILABLE,
};

/** What the changes are held against: the fork point, or the state the person marked as seen. */
export const BASE = { fork: "fork", since: "since" } as const;
export type Base = (typeof BASE)[keyof typeof BASE];

/** The status `work.since` answers when there is no comparison. */
export const SINCE = {
  changes: "changes",
  notMarked: "not_marked",
  nothingNew: "nothing_new",
  gone: "gone",
} as const;

/** The note for a status of `work.since` without changes. */
export const SINCE_NOTE: Record<string, MessageKey> = {
  [SINCE.notMarked]: I18N_KEYS.WORK_SINCE_NOT_MARKED,
  [SINCE.nothingNew]: I18N_KEYS.WORK_SINCE_NOTHING_NEW,
  [SINCE.gone]: I18N_KEYS.WORK_SINCE_GONE,
};

/** What the tab "Review" knows about the review of its work. */
export const REVIEW = {
  loading: "loading",
  none: "none",
  failed: "failed",
  ready: "ready",
} as const;
export type ReviewStatus = (typeof REVIEW)[keyof typeof REVIEW];

/** The states an item of a review has (`ItemState`). */
export const ITEM = { open: "open", checked: "checked", later: "later" } as const;

/** The kinds of an objection, in the order of the dropdown (`ObjectionKind`). */
export const OBJECTION_KINDS = ["wrong", "unwanted", "missing_test", "unclear", "other"] as const;
/** The kind that is chosen first. */
export const OBJECTION_FIRST = "wrong";

/** The text of each kind of objection. */
export const OBJECTION_TEXT: Record<string, MessageKey> = {
  wrong: I18N_KEYS.WORK_REVIEW_KIND_WRONG,
  unwanted: I18N_KEYS.WORK_REVIEW_KIND_UNWANTED,
  missing_test: I18N_KEYS.WORK_REVIEW_KIND_MISSING_TEST,
  unclear: I18N_KEYS.WORK_REVIEW_KIND_UNCLEAR,
  other: I18N_KEYS.WORK_REVIEW_KIND_OTHER,
};

/** The most characters of the reason of an objection (`MAX_OBJECTION_REASON_CHARS`). */
export const REASON_MAX = 500;

/** The table of the items of a review, with its columns. */
export const REVIEW_TABLE_KEY = "work-review";
export const REVIEW_COLUMNS: readonly { id: string; label: MessageKey }[] = [
  { id: "tick", label: I18N_KEYS.WORK_REVIEW_COL_TICK },
  { id: "name", label: I18N_KEYS.WORK_REVIEW_COL_ITEM },
  { id: "state", label: I18N_KEYS.WORK_REVIEW_COL_STATE },
  { id: "objection", label: I18N_KEYS.WORK_REVIEW_COL_OBJECTION },
];

/** The decisions of the person on a plan (`decision` of `work.plan_decide`). */
export const PLAN_DECISION = {
  approved: "approved",
  changesRequested: "changes_requested",
} as const;
export type PlanDecision = (typeof PLAN_DECISION)[keyof typeof PLAN_DECISION];
/** The most characters of the comment with a decision; the server refuses more. */
export const PLAN_COMMENT_MAX = 1000;
/** The states of a plan (`state` of `work.plan`) and their texts. */
export const PLAN_STATE_TEXT: Record<string, MessageKey> = {
  waiting: I18N_KEYS.WORK_PLAN_STATE_WAITING,
  changed_after_approval: I18N_KEYS.WORK_PLAN_STATE_CHANGED,
  approved: I18N_KEYS.WORK_PLAN_STATE_APPROVED,
  changes_requested: I18N_KEYS.WORK_PLAN_STATE_CHANGES,
};
/** The tone of the pill of a state. */
export const PLAN_STATE_TONE: Record<string, string> = {
  waiting: TONE.warn,
  changed_after_approval: TONE.warn,
  approved: TONE.good,
  changes_requested: TONE.neutral,
};
/** The code of the refusal of a decision for a plan that was replaced in the meantime. */
export const PLAN_CHANGED_CODE = "WRK-303";
