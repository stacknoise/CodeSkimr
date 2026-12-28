import { createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { GIT_BLAME_COMMAND, GIT_BLAME_READY, GIT_SYMBOLS_COMMAND } from "./consts";
import type { MainAuthor } from "./symbolBlame";
import type { SymbolInfo } from "./types";

/** What the history says about one member: when a commit last touched its lines, how many commits
 * touched them in 12 months, and the commits of each of those months, the oldest first. */
export interface MemberActivity {
  id: number;
  last: number | null;
  changes: number;
  months: number[];
  /** Who wrote most of the lines; `undefined` while the blame is read or where it gives none. */
  author?: MainAuthor | undefined;
}

/** The activity of the members of a type, by the id of the member. */
export type ActivityById = ReadonlyMap<number, MemberActivity>;

interface SymbolsAnswer {
  enabled: boolean;
  symbols: MemberActivity[];
}

const keyOf = (project: number, info: SymbolInfo): string =>
  JSON.stringify([project, info.id, info.members.map((member) => member.id)]);

/** The lines of the members of a type, as both commands of the history ask for them. */
function linesOf(type: SymbolInfo) {
  return type.members.map((member) => ({
    id: member.id,
    first_line: member.first_line,
    last_line: member.last_line,
  }));
}

interface BlameAnswer {
  state: string;
  symbols: (MainAuthor & { id: number })[];
}

/** The main authors of the members of the type, by the id of the member; empty while the blame
 * is not there (the file is too big, took too long, is busy) or when the call fails. The first
 * call for a file can take a few seconds, so the table does not wait for it. */
async function readAuthors(project: number, type: SymbolInfo): Promise<Map<number, MainAuthor>> {
  try {
    const answer = await runCommand<BlameAnswer>(GIT_BLAME_COMMAND, {
      project,
      path: type.path,
      symbols: linesOf(type),
    });
    return answer.state === GIT_BLAME_READY
      ? new Map(answer.symbols.map((entry) => [entry.id, entry]))
      : new Map();
  } catch {
    return new Map();
  }
}

/** The history of the members of the type that is shown, read with one call, and, once the blame
 * is there, who wrote most of each member. `null` while it is read, while the project does not
 * read its Git history and when the call fails: the member table then has no columns of the
 * history. The answer for another type is never shown. */
export function createMemberHistory(info: () => SymbolInfo): () => ActivityById | null {
  const source = () => {
    const project = activeProject();
    return project === null || info().members.length === 0
      ? null
      : { project, key: keyOf(project, info()), info: info() };
  };
  const [read] = createResource(source, async ({ project, key, info: type }) => {
    try {
      const answer = await runCommand<SymbolsAnswer>(GIT_SYMBOLS_COMMAND, {
        project,
        path: type.path,
        symbols: linesOf(type),
      });
      return { key, found: answer.enabled ? answer.symbols : null };
    } catch {
      // The columns are an addition: without the answer the table is the one without them.
      return { key, found: null };
    }
  });
  // The blame is asked for once the history is known to be on.
  const [blame] = createResource(
    () => (read.latest?.found == null ? null : source()),
    async ({ project, key, info: type }) => ({ key, authors: await readAuthors(project, type) }),
  );
  return () => {
    const project = activeProject();
    const answer = read.latest;
    if (project === null || answer?.found == null || answer.key !== keyOf(project, info())) {
      return null;
    }
    const authors = blame.latest?.key === answer.key ? blame.latest.authors : undefined;
    return new Map(
      answer.found.map((entry) => [entry.id, { ...entry, author: authors?.get(entry.id) }]),
    );
  };
}
