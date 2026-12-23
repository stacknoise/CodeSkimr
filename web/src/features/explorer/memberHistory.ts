import { createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { GIT_SYMBOLS_COMMAND } from "./consts";
import type { SymbolInfo } from "./types";

/** What the history says about one member: when a commit last touched its lines, how many commits
 * touched them in 12 months, and the commits of each of those months, the oldest first. */
export interface MemberActivity {
  id: number;
  last: number | null;
  changes: number;
  months: number[];
}

/** The activity of the members of a type, by the id of the member. */
export type ActivityById = ReadonlyMap<number, MemberActivity>;

interface SymbolsAnswer {
  enabled: boolean;
  symbols: MemberActivity[];
}

const keyOf = (project: number, info: SymbolInfo): string =>
  JSON.stringify([project, info.id, info.members.map((member) => member.id)]);

/** The history of the members of the type that is shown, read with one call. `null` while it is
 * read, while the project does not read its Git history and when the call fails: the member table
 * then has no columns of the history. The answer for another type is never shown. */
export function createMemberHistory(info: () => SymbolInfo): () => ActivityById | null {
  const [read] = createResource(
    () => {
      const project = activeProject();
      return project === null || info().members.length === 0
        ? null
        : { project, key: keyOf(project, info()), info: info() };
    },
    async ({ project, key, info: type }) => {
      try {
        const answer = await runCommand<SymbolsAnswer>(GIT_SYMBOLS_COMMAND, {
          project,
          path: type.path,
          symbols: type.members.map((member) => ({
            id: member.id,
            first_line: member.first_line,
            last_line: member.last_line,
          })),
        });
        return { key, found: answer.enabled ? answer.symbols : null };
      } catch {
        // The columns are an addition: without the answer the table is the one without them.
        return { key, found: null };
      }
    },
  );
  return () => {
    const project = activeProject();
    const answer = read.latest;
    if (project === null || answer?.found == null || answer.key !== keyOf(project, info())) {
      return null;
    }
    return new Map(answer.found.map((entry) => [entry.id, entry]));
  };
}
