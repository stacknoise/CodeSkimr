import { DIFF_MAX_CELLS, NEWLINE } from "./consts";

/** The lines of a text; an empty approved text has none, a proposal always has at least one. */
export function linesOf(text: string, isApproved: boolean): string[] {
  return isApproved && text === "" ? [] : text.split(NEWLINE);
}

/** How many leading and trailing lines two lists share. */
function sharedEnds(a: readonly string[], b: readonly string[]): { head: number; tail: number } {
  const most = Math.min(a.length, b.length);
  let head = 0;
  while (head < most && a[head] === b[head]) {
    head += 1;
  }
  let tail = 0;
  while (tail < most - head && a[a.length - 1 - tail] === b[b.length - 1 - tail]) {
    tail += 1;
  }
  return { head, tail };
}

/** The lengths of the longest common subsequence of the tails `a[i..]` and `b[j..]`, as a table. */
function lengths(a: readonly string[], b: readonly string[]): Uint32Array {
  const width = b.length + 1;
  const table = new Uint32Array((a.length + 1) * width);
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i * width + j] =
        a[i] === b[j]
          ? (table[(i + 1) * width + j + 1] ?? 0) + 1
          : Math.max(table[(i + 1) * width + j] ?? 0, table[i * width + j + 1] ?? 0);
    }
  }
  return table;
}

/** Which lines of `a` and `b` are not in their longest common subsequence: `gone` for `a`, `new`
 * for `b`, as flags by line number. */
function unmatched(
  a: readonly string[],
  b: readonly string[],
): { gone: boolean[]; fresh: boolean[] } {
  const gone = a.map(() => true);
  const fresh = b.map(() => true);
  const width = b.length + 1;
  const table = lengths(a, b);
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      gone[i] = false;
      fresh[j] = false;
      i += 1;
      j += 1;
    } else if ((table[(i + 1) * width + j] ?? 0) >= (table[i * width + j + 1] ?? 0)) {
      i += 1;
    } else {
      j += 1;
    }
  }
  return { gone, fresh };
}

/** The same by sets of lines; used when the table would be too big. */
function bySets(a: readonly string[], b: readonly string[]): { gone: boolean[]; fresh: boolean[] } {
  const inA = new Set(a);
  const inB = new Set(b);
  return { gone: a.map((line) => !inB.has(line)), fresh: b.map((line) => !inA.has(line)) };
}

/** A line diff of the approved text and a proposal (#1147): `gone[i]` says that line `i` of the
 * approved text is not kept, `fresh[j]` that line `j` of the proposal is new. A longest common
 * subsequence decides, so a line that only moved or was repeated shows as changed. */
export function diffLines(
  approved: string,
  text: string,
): { before: string[]; after: string[]; gone: boolean[]; fresh: boolean[] } {
  const before = linesOf(approved, true);
  const after = linesOf(text, false);
  const { head, tail } = sharedEnds(before, after);
  const middleBefore = before.slice(head, before.length - tail);
  const middleAfter = after.slice(head, after.length - tail);
  const inner =
    middleBefore.length * middleAfter.length > DIFF_MAX_CELLS
      ? bySets(middleBefore, middleAfter)
      : unmatched(middleBefore, middleAfter);
  const pad = (flags: boolean[], total: number): boolean[] =>
    [...Array<boolean>(head).fill(false), ...flags, ...Array<boolean>(tail).fill(false)].slice(
      0,
      total,
    );
  return {
    before,
    after,
    gone: pad(inner.gone, before.length),
    fresh: pad(inner.fresh, after.length),
  };
}
