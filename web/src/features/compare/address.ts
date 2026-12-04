import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { ADDRESS, ADDRESS_ON, ADDRESS_RANGE, PLACE_SEPARATOR, SYMBOL_KEY } from "./consts";
import type { SideRef } from "./types";

/** What the address of the screen holds: the question the user asked (ADR 0157). */
export interface CompareAddress {
  left: SideRef | null;
  right: SideRef | null;
  /** The newest snapshot the symbols were read from; `null` when no side is a symbol. */
  snapshot: number | null;
  ignoreWhiteSpace: boolean;
  marks: boolean;
}

/** A side as text: the id of a symbol, or `path:first-last`. */
export function sideText(side: SideRef): string {
  if (SYMBOL_KEY in side) {
    return String(side.symbol);
  }
  return `${side.path}${PLACE_SEPARATOR}${side.first_line}${ADDRESS_RANGE}${side.last_line}`;
}

/** The place `path:first-last`, or `null` when the text is not one. */
function placeOf(value: string): SideRef | null {
  const cut = value.lastIndexOf(PLACE_SEPARATOR);
  const [first, last] = value
    .slice(cut + 1)
    .split(ADDRESS_RANGE)
    .map(Number);
  if (cut <= 0 || !Number.isInteger(first) || !Number.isInteger(last)) {
    return null;
  }
  return { path: value.slice(0, cut), first_line: first as number, last_line: last as number };
}

/** A side from its text, `null` when the text is missing or not known. */
export function sideOf(value: string | null): SideRef | null {
  if (value === null || value === "") {
    return null;
  }
  const symbol = Number(value);
  return Number.isInteger(symbol) ? { symbol } : placeOf(value);
}

/** The snapshot of the address, `null` when it is missing or not a number. */
function snapshotOf(value: string | null): number | null {
  const snapshot = Number(value);
  return value !== null && Number.isInteger(snapshot) ? snapshot : null;
}

/** The address as the screen starts with it; a part that is missing or not known is the default.
 * A comparison needs both sides, so with one missing neither is taken. */
export function readCompareAddress(query: URLSearchParams = readQuery()): CompareAddress {
  const left = sideOf(query.get(ADDRESS.left));
  const right = sideOf(query.get(ADDRESS.right));
  const both = left !== null && right !== null;
  return {
    left: both ? left : null,
    right: both ? right : null,
    snapshot: snapshotOf(query.get(ADDRESS.snapshot)),
    ignoreWhiteSpace: query.get(ADDRESS.ignore) === ADDRESS_ON,
    marks: query.get(ADDRESS.plain) !== ADDRESS_ON,
  };
}

/** Whether a side is a symbol, whose id is only valid for the snapshot it was read from. */
export function isSymbol(side: SideRef | null): boolean {
  return side !== null && SYMBOL_KEY in side;
}

/** Writes the question into the address; what has its default is left out. */
export function writeCompareAddress(now: CompareAddress): void {
  const symbols = isSymbol(now.left) || isSymbol(now.right);
  writeQuery({
    [ADDRESS.left]: now.left === null ? null : sideText(now.left),
    [ADDRESS.right]: now.right === null ? null : sideText(now.right),
    [ADDRESS.snapshot]: symbols && now.snapshot !== null ? String(now.snapshot) : null,
    [ADDRESS.ignore]: now.ignoreWhiteSpace ? ADDRESS_ON : null,
    [ADDRESS.plain]: now.marks ? null : ADDRESS_ON,
  });
}
