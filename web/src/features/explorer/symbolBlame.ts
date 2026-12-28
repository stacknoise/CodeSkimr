import { createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { GIT_BLAME_COMMAND, GIT_BLAME_READY, GIT_BLAME_SYMBOL_ID } from "./consts";
import type { SymbolPlace } from "./symbolCommits";

/** Whether the main author could be named, and if not, why. */
export type BlameState = "off" | "ready" | "too_big" | "too_slow" | "busy" | "unavailable";

/** The person who wrote most of the lines of a symbol, as far as the project shows authors. */
export interface MainAuthor {
  author: string | null;
  /** The share of the lines in percent. */
  share: number;
}

/** What `git_history.blame` answers for one symbol. */
interface BlameAnswer {
  enabled: boolean;
  state: BlameState;
  /** The commit the blame stands at (the head of the repository); `null` unless `state` is ready. */
  stand: string | null;
  symbols: (MainAuthor & { id: number })[];
}

/** What the panel shows of the main author of a symbol. */
export interface SymbolBlame {
  state: BlameState;
  /** The main author; `null` unless `state` is `ready`. */
  main: MainAuthor | null;
  /** The commit the blame stands at; `null` unless `state` is `ready`. */
  stand: string | null;
}

/** The blame the panel shows for an answer; `null` for a ready answer without the symbol. */
export function blameOf(answer: BlameAnswer): SymbolBlame | null {
  if (answer.state !== GIT_BLAME_READY) {
    return { state: answer.state, main: null, stand: null };
  }
  const main = answer.symbols[0];
  return main === undefined ? null : { state: answer.state, main, stand: answer.stand };
}

/** What was read for one place, with the place so that the author of another symbol is never shown
 * under this one. */
interface Read {
  key: string;
  blame: SymbolBlame | null;
}

const keyOf = (place: SymbolPlace): string => JSON.stringify(place);

/** Reads who wrote most of the lines of a symbol, again for another symbol. `undefined` while it
 * is read, `null` if the read failed. The first request for a file computes the blame and can take
 * a few seconds; the rest of the panel does not wait for it. */
export function createSymbolBlame(place: () => SymbolPlace) {
  const [read] = createResource(place, async (asked): Promise<Read> => {
    const key = keyOf(asked);
    try {
      const answer = await runCommand<BlameAnswer>(GIT_BLAME_COMMAND, {
        project: asked.project,
        path: asked.path,
        symbols: [
          { id: GIT_BLAME_SYMBOL_ID, first_line: asked.firstLine, last_line: asked.lastLine },
        ],
      });
      return { key, blame: blameOf(answer) };
    } catch {
      return { key, blame: null };
    }
  });
  return (): SymbolBlame | null | undefined => {
    const found = read.latest;
    return found !== undefined && found.key === keyOf(place()) ? found.blame : undefined;
  };
}
