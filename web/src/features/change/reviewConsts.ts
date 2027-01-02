import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { TONE } from "../../shared/ui/consts";
import type { PillTone } from "../../shared/ui/Pill";

/** The state of an item of a review, by the word the answer uses (ADR 0291). */
export const ITEM_STATE = { open: "open", checked: "checked", later: "later" } as const;
/** How an item stands against the newest snapshot, by the word the answer uses. */
export const FRESHNESS = {
  current: "current",
  content: "content",
  signature: "signature",
  both: "both",
  gone: "gone",
} as const;
/** The two kinds of item, by the word the answer uses. */
export const ITEM_KIND = { symbol: "symbol", file: "file" } as const;

/** What the list shows: the items that still need a look, or one state of them. */
export const REVIEW_FILTER = {
  left: "left",
  all: "all",
  later: "later",
  checked: "checked",
} as const;
/** The filter choices in their order, with their texts. */
export const REVIEW_FILTERS: readonly { id: string; label: MessageKey }[] = [
  { id: REVIEW_FILTER.left, label: I18N_KEYS.CHANGE_REVIEW_FILTER_LEFT },
  { id: REVIEW_FILTER.all, label: I18N_KEYS.CHANGE_REVIEW_FILTER_ALL },
  { id: REVIEW_FILTER.later, label: I18N_KEYS.CHANGE_REVIEW_FILTER_LATER },
  { id: REVIEW_FILTER.checked, label: I18N_KEYS.CHANGE_REVIEW_FILTER_CHECKED },
];

/** The pill of an item that changed since it was checked, by the freshness the answer names. */
export const FRESHNESS_PILL: Record<string, { label: MessageKey; tone: PillTone }> = {
  content: { label: I18N_KEYS.CHANGE_REVIEW_AGAIN_CONTENT, tone: TONE.warn },
  signature: { label: I18N_KEYS.CHANGE_REVIEW_AGAIN_SIGNATURE, tone: TONE.warn },
  both: { label: I18N_KEYS.CHANGE_REVIEW_AGAIN_BOTH, tone: TONE.warn },
  gone: { label: I18N_KEYS.CHANGE_REVIEW_GONE, tone: TONE.neutral },
};

/** Between the parts of the key of an item. */
export const KEY_JOIN = "\u0000";
/** The separator of the parameters of a symbol in its name. */
export const PARAMETER_JOIN = ", ";
/** The key of the rows of the list and the id prefix of its checkboxes. */
export const REVIEW_ROW_PREFIX = "review-item-";
export const SCROLL_KEY_REVIEW = "change-review";

/** The keys of the working mode: Enter checks the symbol and goes on, J and K walk. */
export const KEY_ENTER = "Enter";
export const KEY_NEXT = "j";
export const KEY_PREVIOUS = "k";
/** The elements whose key presses are not the working mode's: a key typed in a field, or a choice stays there. */
export const TYPING_TAGS: readonly string[] = [
  "INPUT",
  "SELECT",
  "TEXTAREA",
  "BUTTON",
  "A",
  "SUMMARY",
];
/** The event of a key press. */
export const EVENT_KEYDOWN = "keydown";

/** The line break and the empty line between the parts of the Markdown of a review. */
export const MD_LINE = "\n";
export const MD_PARAGRAPH = "\n\n";

/** The ways to start a review (mock 150). */
export const SCOPE = { release: "release", last: "last", own: "own" } as const;
/** The name of the group of the choices, so that one of them is chosen at a time. */
export const SCOPE_GROUP = "review-scope";

/** How far a review is, for the table of the reviews. */
export const REVIEW_STAND = { again: "again", done: "done", open: "open" } as const;
/** One of the states in `REVIEW_STAND`. */
export type ReviewStand = (typeof REVIEW_STAND)[keyof typeof REVIEW_STAND];
/** The kinds of row of the code difference, by the word the answer uses. */
export const CODE_ROW = {
  equal: "equal",
  removed: "removed",
  added: "added",
  changed: "changed",
} as const;
/** The marks in front of a line of the code difference. */
export const CODE_MARK = { equal: " ", removed: "-", added: "+" } as const;
/** The reasons why the code cannot be shown, by the word the answer uses, with their texts. */
export const CODE_REASONS: Record<string, MessageKey> = {
  not_git: I18N_KEYS.CHANGE_REVIEW_CODE_NOT_GIT,
  no_commit: I18N_KEYS.CHANGE_REVIEW_CODE_NO_COMMIT,
  no_code: I18N_KEYS.CHANGE_REVIEW_CODE_NO_CODE,
};

/** The group of an item in the queue of the working mode that holds the objected ones. */
export const QUEUE_GROUP_OBJECTED = "objected";
/** The groups of the queue in the order they are walked, and the heading of each. */
export const QUEUE_GROUPS: readonly { id: string; heading: MessageKey }[] = [
  { id: "high", heading: I18N_KEYS.CHANGE_REVIEW_WORK_GROUP_HIGH },
  { id: "medium", heading: I18N_KEYS.CHANGE_REVIEW_WORK_GROUP_MEDIUM },
  { id: "routine", heading: I18N_KEYS.CHANGE_REVIEW_WORK_GROUP_ROUTINE },
  { id: QUEUE_GROUP_OBJECTED, heading: I18N_KEYS.CHANGE_REVIEW_WORK_GROUP_OBJECTED },
];
