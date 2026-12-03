import { createMemo, createResource, type Resource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { projects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { COMMAND_PATTERNS_FIND } from "./consts";
import type { PatternsAnswer } from "./types";

/** Whether the places of a project can be asked: it is open and its first scan is done. */
export function scanned(row: ProjectRow | undefined): row is ProjectRow {
  return row !== undefined && row.scan !== null;
}

/** The places of the design patterns in the newest scan of a project (`patterns.find`). Nothing is
 * asked without a scanned project. The list is read again when the project, its newest scan or its
 * running state changes. */
export function createPatternPlaces(
  row: () => ProjectRow | undefined,
): Resource<PatternsAnswer | undefined> {
  const source = createMemo(() => {
    const found = row();
    return scanned(found)
      ? { project: found.id, snapshot: found.scan?.snapshot ?? null, running: found.running }
      : false;
  });
  const [answer] = createResource(source, (input) =>
    runCommand<PatternsAnswer>(COMMAND_PATTERNS_FIND, { project: input.project }),
  );
  return answer;
}

/** The open project and its places: the row of the project that is open (if any) and the answer of
 * `patterns.find` for it. */
export function createOpenPlaces(): {
  row: () => ProjectRow | undefined;
  places: Resource<PatternsAnswer | undefined>;
} {
  const row = createMemo(() => projects().find((candidate) => candidate.id === activeProject()));
  return { row, places: createPatternPlaces(row) };
}
