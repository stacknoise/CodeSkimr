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
}

/** The history the panel shows for an answer. */
export function historyOf(answer: FileAnswer): SymbolHistory {
  return {
    enabled: answer.enabled,
    total: answer.commits.length,
    more: answer.commits.length >= GIT_HISTORY_READ_LIMIT,
    latest: answer.commits.slice(0, GIT_HISTORY_LATEST),
  };
}

/** The place of a symbol whose history is read. */
export interface SymbolPlace {
  project: number;
  path: string;
  firstLine: number;
  lastLine: number;
}

/** Reads the commits that changed the lines of a symbol, again for another symbol. `undefined`
 * while it is read, `null` if the read failed. */
export function createSymbolHistory(place: () => SymbolPlace) {
  const [read] = createResource(place, async (asked): Promise<SymbolHistory | null> => {
    try {
      const answer = await runCommand<FileAnswer>(GIT_FILE_COMMAND, {
        project: asked.project,
        path: asked.path,
        first_line: asked.firstLine,
        last_line: asked.lastLine,
        limit: GIT_HISTORY_READ_LIMIT,
      });
      return historyOf(answer);
    } catch {
      return null;
    }
  });
  return () => read.latest;
}
