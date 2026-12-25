import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { IconName } from "../../shared/ui/Icon";

/** The command that forgets the closed jobs of the list (`jobs.clear`, ADR 0123). */
export const COMMAND_JOBS_CLEAR = "jobs.clear";

/** Ids of the button, the panel and its parts. */
export const JOBS_BUTTON_ID = "jobs-button";
export const JOBS_PANEL_ID = "jobs-panel";
export const JOBS_BODY_ID = "jobs-body";
export const JOBS_TAB_PREFIX = "jobs-tab-";

/** The tabs of the panel, in the order of the mock. */
export const TAB = { running: "running", waiting: "waiting", ended: "ended" } as const;
export type TabId = (typeof TAB)[keyof typeof TAB];
export const TABS: readonly TabId[] = [TAB.running, TAB.waiting, TAB.ended];
export const TAB_NAME: Record<TabId, MessageKey> = {
  running: I18N_KEYS.JOBS_TAB_RUNNING,
  waiting: I18N_KEYS.JOBS_TAB_WAITING,
  ended: I18N_KEYS.JOBS_TAB_ENDED,
};

export const TAB_STOP = { reachable: 0, skipped: -1 } as const;

/** The largest number the badge of the button writes out, and what it writes above it. */
export const BADGE_MAX = 99;
export const BADGE_OVER = "99+";
/** What the badge says when nothing runs but a job failed that nobody has seen. */
export const BADGE_FAILED = "!";

/** How many closed jobs the server keeps (`JOBS_ENDED_KEEP` in the application crate). */
export const ENDED_KEPT = 20;

/** The kinds of a job (`JobKind` in the domain crate). */
export const KIND = {
  scan: "scan",
  level2: "level2",
  stats: "stats",
  export: "export",
  rules: "rules",
  compact: "compact",
  sweep: "sweep",
  ai_explain: "ai_explain",
  ai_review: "ai_review",
  git_import: "git_import",
  git_knowledge: "git_knowledge",
} as const;
export const KIND_TEXT: Record<string, MessageKey> = {
  scan: I18N_KEYS.JOBS_KIND_SCAN,
  level2: I18N_KEYS.JOBS_KIND_LEVEL2,
  stats: I18N_KEYS.JOBS_KIND_STATS,
  export: I18N_KEYS.JOBS_KIND_EXPORT,
  rules: I18N_KEYS.JOBS_KIND_RULES,
  compact: I18N_KEYS.JOBS_KIND_COMPACT,
  sweep: I18N_KEYS.JOBS_KIND_SWEEP,
  ai_explain: I18N_KEYS.JOBS_KIND_AI_EXPLAIN,
  ai_review: I18N_KEYS.JOBS_KIND_AI_REVIEW,
  git_import: I18N_KEYS.JOBS_KIND_GIT_IMPORT,
  git_knowledge: I18N_KEYS.JOBS_KIND_GIT_KNOWLEDGE,
};

/** The icon of a state of a job. */
export const STATUS_ICON: Record<string, IconName> = {
  waiting: "clock",
  running: "busy",
  finished: "check",
  failed: "alert",
  cancelled: "halt",
  lost: "alert",
  skipped: "halt",
};
/** The icon of a state this version does not know. */
export const STATUS_ICON_UNKNOWN: IconName = "halt";

/** The tone of a status the table does not know. */
export const TONE_UNKNOWN = "quiet";

/** The full bar, in percent. */
export const PERCENT_FULL = 100;

/** The tone of the chip and the icon of a state of a job. */
export const STATUS_TONE: Record<string, "busy" | "good" | "bad" | "quiet"> = {
  waiting: "quiet",
  running: "busy",
  finished: "good",
  failed: "bad",
  cancelled: "quiet",
  lost: "bad",
  skipped: "quiet",
};

/** Lengths of time in milliseconds, and the span below which seconds are written with a decimal. */
export const SPAN = {
  second: 1000,
  minute: 60_000,
  hour: 3_600_000,
  decimalBelow: 10_000,
} as const;
/** The decimals of a span of seconds below `SPAN.decimalBelow`. */
export const SPAN_DECIMALS = 1;
/** The separator of the parts of a line under the title of a job. */
export const META_SEPARATOR = " · ";

/** How often the elapsed times move while the panel is open and a job runs, in milliseconds. */
export const CLOCK_TICK_MS = 1000;

/** The states of a job that ended without a result: only these can be run again. */
export const RETRY_STATUSES: readonly string[] = ["failed", "cancelled", "lost"];
