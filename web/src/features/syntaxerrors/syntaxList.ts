import { createMemo, createResource, type Resource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ProjectRow } from "../projects/types";
import { COMMAND_SYNTAX_ERRORS } from "../scan/consts";
import type { SyntaxErrorsAnswer } from "../scan/types";

/** The files the newest scan of a project read with syntax errors (`scans.syntax_errors`). The list
 * is read again when the project, its newest scan or its running state changes; `beforeLoad` runs
 * before each read. */
export function createSyntaxErrors(
  row: () => ProjectRow,
  beforeLoad?: () => void,
): Resource<SyntaxErrorsAnswer> {
  const source = createMemo(() => ({
    project: row().id,
    snapshot: row().scan?.snapshot ?? null,
    running: row().running,
  }));
  const [answer] = createResource(source, (input) => {
    beforeLoad?.();
    return runCommand<SyntaxErrorsAnswer>(COMMAND_SYNTAX_ERRORS, { project: input.project });
  });
  return answer;
}
