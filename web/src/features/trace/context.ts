import { runCommand } from "../../shared/api/commands";
import type { Place, UsagesAnswer } from "../usages/types";
import { WAY } from "../usages/consts";
import type { ForSymbolAnswer } from "../reach/types";
import { GIT_BLAME_READY } from "../explorer/consts";
import type { MainAuthor } from "../explorer/symbolBlame";
import { COMMAND, SETTLED_OK } from "./consts";
import type { TraceSymbol } from "./types";

/** How many steps from the symbol the callers are read: the direct ones. */
const CALLER_DEPTH = 1;
/** How many tests one call names; the count of the answer is the total. */
const TEST_SAMPLE = 1;

/** What the scan, the tests and the Git history say about the symbol of a frame (mock 155a). Each
 * part is `null` where its command failed or has nothing to say, so one failure hides one row. */
export interface FrameContext {
  layer: string | null;
  callers: { total: number; first: Place | null } | null;
  tests: number | null;
  /** When a commit last touched the lines of the symbol, in seconds since 1970. */
  changed: number | null;
}

interface HistoryAnswer {
  enabled: boolean;
  symbols: { id: number; last: number | null }[];
}

interface BlameAnswer {
  state: string;
  symbols: (MainAuthor & { id: number })[];
}

/** The place of the symbol in the lines of its file, as both Git commands ask for it. */
const linesOf = (symbol: TraceSymbol) => [
  { id: symbol.id, first_line: symbol.first_line, last_line: symbol.last_line },
];

/** The direct callers of a symbol, as `usages.query` answers them. */
function readIncoming(project: number, symbol: number): Promise<UsagesAnswer> {
  return runCommand<UsagesAnswer>(COMMAND.usages, {
    project,
    symbol,
    way: WAY.incoming,
    depth: CALLER_DEPTH,
    include_tests: false,
  });
}

async function readUsages(project: number, symbol: TraceSymbol) {
  const answer = await readIncoming(project, symbol.id);
  return {
    layer: answer.symbol.layer,
    callers: { total: answer.incoming?.total ?? 0, first: answer.incoming?.hits[0]?.from ?? null },
  };
}

async function readTests(project: number, symbol: TraceSymbol): Promise<number> {
  const answer = await runCommand<ForSymbolAnswer>(COMMAND.tests, {
    project,
    symbol: symbol.id,
    only_checked: false,
    limit: TEST_SAMPLE,
  });
  return answer.total;
}

async function readChanged(project: number, symbol: TraceSymbol): Promise<number | null> {
  const answer = await runCommand<HistoryAnswer>(COMMAND.history, {
    project,
    path: symbol.path,
    symbols: linesOf(symbol),
  });
  return answer.enabled ? (answer.symbols[0]?.last ?? null) : null;
}

/** What a settled call came to: its value, `null` if it failed. */
export function valueOf<T>(result: PromiseSettledResult<T>): T | null {
  return result.status === SETTLED_OK ? result.value : null;
}

/** The facts about the symbol; a command that fails leaves its part empty. */
export async function readContext(project: number, symbol: TraceSymbol): Promise<FrameContext> {
  const [usages, tests, changed] = await Promise.allSettled([
    readUsages(project, symbol),
    readTests(project, symbol),
    readChanged(project, symbol),
  ]);
  const read = valueOf(usages);
  return {
    layer: read?.layer ?? null,
    callers: read?.callers ?? null,
    tests: valueOf(tests),
    changed: valueOf(changed),
  };
}

/** Who wrote most of the lines of the symbol; `null` while the blame is not ready or fails. The
 * first call for a file can take a few seconds, so the rows do not wait for it. */
export async function readAuthor(project: number, symbol: TraceSymbol): Promise<string | null> {
  try {
    const answer = await runCommand<BlameAnswer>(COMMAND.blame, {
      project,
      path: symbol.path,
      symbols: linesOf(symbol),
    });
    return answer.state === GIT_BLAME_READY ? (answer.symbols[0]?.author ?? null) : null;
  } catch {
    return null;
  }
}

/** The callers (ids) of a symbol: the symbols of the places that use it directly. */
export async function callerIds(project: number, symbol: number): Promise<Set<number>> {
  const answer = await readIncoming(project, symbol);
  return new Set((answer.incoming?.hits ?? []).map((hit) => hit.from.id));
}
