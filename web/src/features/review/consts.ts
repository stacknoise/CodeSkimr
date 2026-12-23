import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";

/** The commands of the AI code review (ADR 0257 point 2, crates/app/src/ui_commands/consts.rs). */
export const REVIEW_COMMAND = {
  preview: "symbols.review_ai_preview",
  start: "symbols.review_ai_start",
  get: "symbols.review_ai_get",
  cancel: "symbols.review_ai_cancel",
} as const;

/** Milliseconds between two looks at a review that runs. */
export const REVIEW_POLL_MS = 2000;
/** Milliseconds between two ticks of the counter of the running time. */
export const REVIEW_TICK_MS = 1000;
/** Milliseconds in a second. */
export const MS_PER_SECOND = 1000;

/** The focus of a review, as the server names it (ADR 0257 point 6). */
export const FOCUS = {
  general: "general",
  errorsSecurity: "errors_security",
  maintainability: "maintainability",
  performance: "performance",
} as const;
export type ReviewFocus = (typeof FOCUS)[keyof typeof FOCUS];

/** The texts of the focus choices, in the order of the dropdown (the natural order: "General" first). */
export const FOCUS_CHOICES: readonly { id: ReviewFocus; key: MessageKey }[] = [
  { id: FOCUS.general, key: I18N_KEYS.REVIEW_FOCUS_GENERAL },
  { id: FOCUS.errorsSecurity, key: I18N_KEYS.REVIEW_FOCUS_ERRORS },
  { id: FOCUS.maintainability, key: I18N_KEYS.REVIEW_FOCUS_MAINTAINABILITY },
  { id: FOCUS.performance, key: I18N_KEYS.REVIEW_FOCUS_PERFORMANCE },
];

/** The state of a review, as the server names it. */
export const STATE = {
  running: "running",
  done: "done",
  failed: "failed",
  cancelled: "cancelled",
} as const;
export type ReviewState = (typeof STATE)[keyof typeof STATE];

/** The severity of a finding, as the server names it (ADR 0257 point 6). */
export const SEVERITY = { high: "high", medium: "medium", low: "low", note: "note" } as const;
export type Severity = (typeof SEVERITY)[keyof typeof SEVERITY];

/** The text of a severity. */
export const SEVERITY_KEY: Record<Severity, MessageKey> = {
  high: I18N_KEYS.REVIEW_SEVERITY_HIGH,
  medium: I18N_KEYS.REVIEW_SEVERITY_MEDIUM,
  low: I18N_KEYS.REVIEW_SEVERITY_LOW,
  note: I18N_KEYS.REVIEW_SEVERITY_NOTE,
};

/** The providers the review names, as the server names them (`explain.ai.provider`). */
export const PROVIDER_KEY: Record<string, MessageKey | undefined> = {
  anthropic: I18N_KEYS.REVIEW_PROVIDER_ANTHROPIC,
  local: I18N_KEYS.REVIEW_PROVIDER_LOCAL,
};

/** The "key check" of the preview: no key was found in the text that is sent. */
export const KEY_CHECK_CLEAN = "clean";

/** The joiner of the first and the last line of a finding: "15–16". */
export const RANGE_JOINER = "–";
/** The joiner of the parts of a line of facts. */
export const FACT_JOINER = " · ";
/** Separates two findings in the copied text. */
export const COPY_GAP = "\n\n";
/** Seconds in a minute and the digits of the seconds in the clock "m:ss". */
export const SECONDS_PER_MINUTE = 60;
export const SECOND_DIGITS = 2;
/** A line break, the pad of the seconds and the separator of the clock "m:ss". */
export const LINE_BREAK = "\n";
export const CLOCK_PAD = "0";
export const CLOCK_SEPARATOR = ":";

/** Percent, for the bar of the size of a unit. */
export const PERCENT = 100;
