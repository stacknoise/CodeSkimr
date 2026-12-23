import { createSignal } from "solid-js";
import { readSetting, writeSetting } from "../settings/storage";
import { HIGHLIGHT_OFF, HIGHLIGHT_STORAGE_KEY } from "./consts";

const [on, setOn] = createSignal(readSetting(HIGHLIGHT_STORAGE_KEY) !== HIGHLIGHT_OFF);

/** Whether a view marks what a scan changed. On unless the user switched it off; the views read
 * their data again after a scan in either case (ADR 0275). */
export const highlightChanges = on;

/** Chooses whether changes are marked; the choice is kept in this browser. */
export function setHighlightChanges(value: boolean): void {
  setOn(value);
  writeSetting(HIGHLIGHT_STORAGE_KEY, value ? null : HIGHLIGHT_OFF);
}
