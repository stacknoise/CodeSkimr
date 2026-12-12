import type { CallOut, Participant, PlaceOut, SequenceAnswer } from "../../sequence/types";
import { shortName } from "../../sequence/layout";
import { END_JOIN, FIRST_CALL, OWNER_SEPARATORS, PROBABLE } from "./consts";
import type { PathAnswer, RouteOut } from "./types";

/** Where the last separator of a name stands and how long it is; `null` for a name without one. */
function lastSeparator(name: string): { at: number; length: number } | null {
  const found = OWNER_SEPARATORS.map((separator) => ({
    at: name.lastIndexOf(separator),
    length: separator.length,
  })).filter((one) => one.at >= 0);
  return found.reduce<{ at: number; length: number } | null>(
    (best, one) => (best === null || one.at > best.at ? one : best),
    null,
  );
}

/** The class or module that owns a symbol: its name without the last segment. */
export function ownerOf(qualified: string): string {
  const last = lastSeparator(qualified);
  return last === null ? qualified : qualified.slice(0, last.at);
}

/** The column of an owner: its short name and the namespace in front of it (as the server cuts it
 * for `symbols.sequence`). */
export function columnOf(owner: string): Participant {
  const last = lastSeparator(owner);
  return last === null
    ? { key: owner, name: owner, module: "" }
    : {
        key: owner,
        name: owner.slice(last.at + last.length),
        module: owner.slice(0, last.at),
      };
}

/** Gives the columns an index by their owner, in the order they are first met. */
function columnsOf(route: RouteOut): {
  columns: Participant[];
  indexOf: (place: PlaceOut) => number;
} {
  const columns: Participant[] = [];
  const indexOf = (place: PlaceOut): number => {
    const owner = ownerOf(place.qualified_name);
    const known = columns.findIndex((column) => column.key === owner);
    if (known >= 0) {
      return known;
    }
    columns.push(columnOf(owner));
    return columns.length - 1;
  };
  route.steps.forEach((step) => {
    indexOf(step.caller);
    indexOf(step.callee);
  });
  return { columns, indexOf };
}

/** The steps of one path as the answer of the sequence view, so that its pure layout draws only the
 * calls of the path. Each call is nested in the one before: the path is one chain of calls. */
export function asSequence(route: RouteOut, answer: PathAnswer): SequenceAnswer {
  const { columns, indexOf } = columnsOf(route);
  const calls: CallOut[] = route.steps.map((step, at) => ({
    number: at + FIRST_CALL,
    depth: at,
    from: indexOf(step.caller),
    to: indexOf(step.callee),
    caller: step.caller,
    callee: step.callee,
    path: step.path,
    line: step.line,
    confidence: step.confidence,
    verified: step.verified,
    candidates: step.alternatives,
  }));
  return {
    snapshot: answer.snapshot,
    start: answer.from,
    depth: route.length,
    participants: columns,
    calls,
    cut: 0,
  };
}

/** Whether a step is only presumed. */
export function stepPresumed(step: { confidence: string }): boolean {
  return step.confidence === PROBABLE;
}

/** The short form of a qualified name for a narrow place: the owner and the name (`Class.method`),
 * without the namespace in front. The whole name belongs in the tooltip. */
export function shortEnd(qualified: string): string {
  const owner = ownerOf(qualified);
  return owner === qualified
    ? qualified
    : [columnOf(owner).name, shortName(qualified)].join(END_JOIN);
}
