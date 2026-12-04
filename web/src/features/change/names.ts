import { NAME_SEPARATORS } from "../usages/consts";
import { NOT_FOUND, OBJECT_KEY_JOIN } from "./consts";

/** A qualified name in the two parts a list shows: the name of the symbol itself and, smaller
 * under it, where it lives. */
export interface SplitName {
  short: string;
  owner: string;
}

/** Cuts a qualified name at its last `.`, `::` or `=>`; a name without a separator has no owner. */
export function splitName(qualified: string): SplitName {
  let cut = NOT_FOUND;
  let length = 0;
  for (const separator of NAME_SEPARATORS) {
    const at = qualified.lastIndexOf(separator);
    if (at > cut) {
      cut = at;
      length = separator.length;
    }
  }
  return cut === NOT_FOUND
    ? { short: qualified, owner: "" }
    : { short: qualified.slice(cut + length), owner: qualified.slice(0, cut) };
}

/** What a column of names sorts by: the name of the symbol first, then the whole name, so equal
 * names of different owners keep their order. */
export function nameSortValue(qualified: string): string {
  return `${splitName(qualified).short}${OBJECT_KEY_JOIN}${qualified}`;
}
