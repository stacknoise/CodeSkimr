import { createMemo, createResource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { level2DoneOf } from "../projects/level2run";
import { projectsReadCount } from "../projects/projects";
import type { ProjectRow } from "../projects/types";

/** Reads a list of a project with `command` and reads it again when the newest snapshot changes,
 * when the running state changes and whenever the list of projects was read, since a scan without
 * changes alters no value of the row, and when a pass of level 2 ended, which counts the symbols and
 * references of the snapshot again. Used by the lists of the tab "Scan". */
export function createProjectList<T>(row: () => ProjectRow, command: string) {
  const source = createMemo(() => ({
    project: row().id,
    snapshot: row().scan?.snapshot ?? null,
    created: row().scan?.created ?? null,
    running: row().running,
    reads: projectsReadCount(),
    level2: level2DoneOf(row().id),
  }));
  const [answer] = createResource(source, (input) =>
    runCommand<T>(command, { project: input.project }),
  );
  return answer;
}
