/** Attribute of a box that scrolls and whose position a screen keeps (ADR 0157). */
export const SCROLL_KEY_ATTRIBUTE = "data-scroll-key";

/** Selector of the boxes whose scroll position is kept. */
export const SCROLL_KEY_SELECTOR = `[${SCROLL_KEY_ATTRIBUTE}]`;

/** The event of a box that scrolls; it does not bubble, so it is heard while it descends. */
export const SCROLL_EVENT = "scroll";

/** The pause after the last scroll before the position is written to the entry of the history. */
export const SCROLL_SAVE_MS = 150;

/** How many frames a restore of the scroll waits for the rows to appear. */
export const SCROLL_RESTORE_FRAMES = 30;

/** The start of the query of an address, and the separator of its parts. */
export const QUERY_START = "?";
