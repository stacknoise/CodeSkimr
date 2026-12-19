import type { GroupInfo } from "./groupConsts";
import type { ProjectRow } from "./types";

/** One entry of the list of projects: a project, how deep it stands and what it is in a group. */
export interface ListEntry {
  row: ProjectRow;
  /** 0 for a project and a main project, 1 for a sub project below its main project. */
  depth: number;
  /** For a main project: the number of its sub projects; `null` for every other entry. */
  subs: number | null;
}

/** The entries of the list in the order of the screen (mock 108 B): a main project is followed by
 * its sub projects while it is open; a project that no main project holds stands where its name
 * puts it. A filter shows the projects whose name holds the text, and the main project of a hit,
 * open. */
export function arrange(
  rows: readonly ProjectRow[],
  groups: readonly GroupInfo[],
  state: { filter: string; closed: ReadonlySet<number> },
): ListEntry[] {
  const needle = state.filter.trim().toLowerCase();
  const byId = new Map(rows.map((row) => [row.id, row]));
  const held = new Set(groups.flatMap((group) => group.subs.map((sub) => sub.project)));
  const hit = (row: ProjectRow) => row.name.toLowerCase().includes(needle);
  const entries: ListEntry[] = [];
  for (const row of rows.filter((known) => !held.has(known.id))) {
    const group = groups.find((found) => found.main === row.id);
    const subs = (group?.subs ?? [])
      .map((sub) => byId.get(sub.project))
      .filter((sub): sub is ProjectRow => sub !== undefined);
    const shown = subs.filter((sub) => needle === "" || hit(sub));
    if (needle !== "" && !hit(row) && shown.length === 0) {
      continue;
    }
    entries.push({ row, depth: 0, subs: group === undefined ? null : subs.length });
    if (group !== undefined && (needle !== "" || !state.closed.has(row.id))) {
      entries.push(...shown.map((sub) => ({ row: sub, depth: 1, subs: null })));
    }
  }
  return entries;
}

/** How many of the projects are sub projects. */
export function subCount(groups: readonly GroupInfo[]): number {
  return groups.reduce((sum, group) => sum + group.subs.length, 0);
}

/** A copy of the set with `item` removed if it was in, added if it was not. */
export function flipped<T>(all: ReadonlySet<T>, item: T): ReadonlySet<T> {
  const next = new Set(all);
  if (!next.delete(item)) {
    next.add(item);
  }
  return next;
}
