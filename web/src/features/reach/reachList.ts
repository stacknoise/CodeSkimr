import { createMemo, createResource, type Resource } from "solid-js";
import { SORT_DIRECTION } from "../../shared/table/consts";
import { runCommand } from "../../shared/api/commands";
import type { ProjectRow } from "../projects/types";
import {
  COMMAND_FOR_SYMBOL,
  COMMAND_UNTESTED,
  PANEL_TEST_LIMIT,
  REACH_LIMIT,
  VISIBILITY_ALL,
} from "./consts";
import { serverColumn } from "./reachOrder";
import type { ForSymbolAnswer, ReachFilters, UntestedAnswer } from "./types";

/** The list of the code by how near the tests reach it. It is read again when the project, its
 * newest scan, its running state or a filter changes. */
export function createReachList(
  row: () => ProjectRow,
  filters: () => ReachFilters,
): Resource<UntestedAnswer> {
  const source = createMemo(() => ({
    project: row().id,
    snapshot: row().scan?.snapshot ?? null,
    running: row().running,
    ...filters(),
  }));
  const [answer] = createResource(source, (input) =>
    runCommand<UntestedAnswer>(COMMAND_UNTESTED, {
      project: input.project,
      filter: input.filter,
      visibility: input.visibility === VISIBILITY_ALL ? undefined : input.visibility,
      language: input.language ?? undefined,
      only_checked: input.onlyChecked,
      sort:
        input.sort === null
          ? undefined
          : {
              column: serverColumn(input.sort.column),
              descending: input.sort.direction === SORT_DIRECTION.descending,
            },
      limit: REACH_LIMIT,
    }),
  );
  return answer;
}

/** The tests that reach the selected symbol; nothing is read while no symbol is selected. */
export function createReachingTests(
  project: () => number,
  symbol: () => number | null,
  onlyChecked: () => boolean,
): Resource<ForSymbolAnswer | undefined> {
  const source = createMemo(() => {
    const id = symbol();
    return id === null ? false : { project: project(), symbol: id, onlyChecked: onlyChecked() };
  });
  const [answer] = createResource(source, (input) =>
    runCommand<ForSymbolAnswer>(COMMAND_FOR_SYMBOL, {
      project: input.project,
      symbol: input.symbol,
      only_checked: input.onlyChecked,
      limit: PANEL_TEST_LIMIT,
    }),
  );
  return answer;
}
