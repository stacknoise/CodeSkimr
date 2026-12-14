import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import {
  DEFAULT_DEPTH,
  DEFAULT_PATHS,
  DEPTHS,
  END_TEXT_SEPARATOR,
  PATH_ADDRESS,
  DEFAULT_SHOWN,
  PATH_COUNTS,
  SHOWN,
  type Shown,
} from "./consts";
import type { PathEnd } from "./types";
import { ADDRESS_ON } from "../graph/consts";

/** What the address of the page "Path" holds: the ends and the limits of the question (ADR 0157). */
export interface PathAddress {
  from: PathEnd | null;
  to: PathEnd | null;
  depth: number;
  count: number;
  tests: boolean;
  shown: Shown;
}

/** Whether the query carries a part of the question of this page. */
export function hasPathAddress(query: URLSearchParams = readQuery()): boolean {
  return Object.values(PATH_ADDRESS).some((name) => query.has(name));
}

/** An end is written as its id and its name, so that the page can name it before any search ends. */
function readEnd(text: string | null): PathEnd | null {
  const [idText = "", ...name] = (text ?? "").split(END_TEXT_SEPARATOR);
  const id = idText === "" ? Number.NaN : Number(idText);
  return Number.isInteger(id) && name.length > 0
    ? { id, name: name.join(END_TEXT_SEPARATOR) }
    : null;
}

function writeEnd(end: PathEnd | null): string | null {
  return end === null ? null : `${end.id}${END_TEXT_SEPARATOR}${end.name}`;
}

/** The choice of a number from the ones the page offers, else the default. */
function readChoice(text: string | null, offered: readonly number[], other: number): number {
  const value = Number(text);
  return text !== null && offered.includes(value) ? value : other;
}

/** The address as the page starts with it: a part that is missing or not known is the default. */
export function readPathAddress(query: URLSearchParams = readQuery()): PathAddress {
  return {
    from: readEnd(query.get(PATH_ADDRESS.from)),
    to: readEnd(query.get(PATH_ADDRESS.to)),
    depth: readChoice(query.get(PATH_ADDRESS.depth), DEPTHS, DEFAULT_DEPTH),
    count: readChoice(query.get(PATH_ADDRESS.count), PATH_COUNTS, DEFAULT_PATHS),
    tests: query.get(PATH_ADDRESS.tests) === ADDRESS_ON,
    shown:
      Object.values(SHOWN).find((each) => each === query.get(PATH_ADDRESS.shown)) ?? DEFAULT_SHOWN,
  };
}

/** Writes the question into the address; what is the default is left out. */
export function writePathAddress(now: PathAddress): void {
  writeQuery({
    [PATH_ADDRESS.from]: writeEnd(now.from),
    [PATH_ADDRESS.to]: writeEnd(now.to),
    [PATH_ADDRESS.depth]: now.depth === DEFAULT_DEPTH ? null : String(now.depth),
    [PATH_ADDRESS.count]: now.count === DEFAULT_PATHS ? null : String(now.count),
    [PATH_ADDRESS.tests]: now.tests ? ADDRESS_ON : null,
    [PATH_ADDRESS.shown]: now.shown === DEFAULT_SHOWN ? null : now.shown,
  });
}
