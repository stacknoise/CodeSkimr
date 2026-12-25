import { createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { GIT_FILE_COMMAND, GIT_HISTORY_LATEST, GIT_HISTORY_READ_LIMIT } from "./consts";

/** One commit that changed the lines of a symbol, as `git_history.file` answers it. The subject is
 * text of a foreign repository: it is shown as text and nothing is done because of it. */
export interface SymbolCommit {
  commit: string;
  committed: number;
  subject: string;
  /** Who wrote it as far as the project shows authors; `null` if it shows none. */
  author: string | null;
  tickets: string[];
}

/** What `git_history.file` answers for the lines of a symbol. */
interface FileAnswer {
  enabled: boolean;
  approximate: boolean;
  commits: SymbolCommit[];
}

/** What the panel shows of the history of a symbol. */
export interface SymbolHistory {
  /** Whether the project reads its Git history. */
  enabled: boolean;
  /** How many commits changed the lines of the symbol; at most the number read. */
  total: number;
  /** Whether more commits exist than were read, so `total` is a lower bound. */
  more: boolean;
  /** The newest commits, newest first. */
  latest: SymbolCommit[];
  /** All commits that were read, newest first. */
  commits: SymbolCommit[];
}

/** The history the panel shows for an answer. */
export function historyOf(answer: FileAnswer): SymbolHistory {
  return {
    enabled: answer.enabled,
    total: answer.commits.length,
    more: answer.commits.length >= GIT_HISTORY_READ_LIMIT,
    latest: answer.commits.slice(0, GIT_HISTORY_LATEST),
    commits: answer.commits,
  };
}

/** The place of a symbol whose history is read. */
export interface SymbolPlace {
  project: number;
  path: string;
  firstLine: number;
  lastLine: number;
}

/** What was read for one place, with the place so that the history of another symbol is never
 * shown under this one. */
interface Read {
  key: string;
  /** What was read; `null` if the read failed. */
  history: SymbolHistory | null;
}

const keyOf = (place: SymbolPlace): string => JSON.stringify(place);

/** Reads the commits that changed the lines of a symbol, again for another symbol. `undefined`
 * while the history of this symbol is read, `null` if the read failed. */
export function createSymbolHistory(place: () => SymbolPlace) {
  const [read] = createResource(place, async (asked): Promise<Read> => {
    const key = keyOf(asked);
    try {
      const answer = await runCommand<FileAnswer>(GIT_FILE_COMMAND, {
        project: asked.project,
        path: asked.path,
        first_line: asked.firstLine,
        last_line: asked.lastLine,
        limit: GIT_HISTORY_READ_LIMIT,
      });
      return { key, history: historyOf(answer) };
    } catch {
      return { key, history: null };
    }
  });
  return (): SymbolHistory | null | undefined => {
    const found = read.latest;
    return found !== undefined && found.key === keyOf(place()) ? found.history : undefined;
  };
}
