/** Milliseconds in which several reports of new data of one project are merged into one: stage 1
 * and its follow-up events of one scan must refresh a screen once (ADR 0275). */
export const MERGE_MS = 400;

/** Above this many marks, or this share of the items, single items do not glow (ADR 0275). */
export const TOO_MANY: { rows: number; share: number } = { rows: 200, share: 1 / 3 };

/** What a scan did to an item (ADR 0275). */
export const MARK = { new: "new", changed: "changed", removed: "removed" } as const;

/** The selector of a dialog that keeps the screen behind it as it is (ADR 0275). */
export const MODAL_SELECTOR = '[aria-modal="true"]';

/** The most cells of the table that a line diff may fill; a larger pair of texts is not compared. */
export const MAX_DIFF_CELLS = 250_000;

/** The key in `localStorage` under which the user's choice to mark changes is kept. */
export const HIGHLIGHT_STORAGE_KEY = "codeskimr.highlight-changes";

/** The stored value of "off"; no stored value means "on" (ADR 0275). */
export const HIGHLIGHT_OFF = "off";
