import { createMemo, createResource, createSignal, type Resource } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { SORT_DIRECTION } from "../../shared/table/consts";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { projects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import { COMMAND_PATTERNS_FIND } from "./consts";
import { LESSONS } from "./lessons.generated";
import { placesLanguage, placesSort } from "./patterns";
import { patternName } from "./PlacesTab";
import type { PatternsAnswer } from "./types";

/** Whether the last answer was cut at the limit, so that a sort holds back other places. */
const [cutAtLimit, setCutAtLimit] = createSignal(false);

/** The sort the server applies before it cuts the places (ADR 0205), as input of `patterns.find`;
 * only asked for while the answer is cut, because otherwise the table sorts all places itself. */
function sortInput(): {
  sort?: { column: string; descending: boolean };
  pattern_order?: string[];
} {
  const state = placesSort();
  if (state === null || !cutAtLimit()) {
    return {};
  }
  return {
    sort: { column: state.column, descending: state.direction === SORT_DIRECTION.descending },
    pattern_order: sortedOptions(
      LESSONS.map((lesson) => lesson.id),
      patternName,
    ),
  };
}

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
      ? {
          project: found.id,
          snapshot: found.scan?.snapshot ?? null,
          running: found.running,
          sort: sortInput(),
          language: placesLanguage(),
        }
      : false;
  });
  const [answer] = createResource(source, async (input) => {
    const read = await runCommand<PatternsAnswer>(COMMAND_PATTERNS_FIND, {
      project: input.project,
      ...input.sort,
      language: input.language,
    });
    setCutAtLimit(read.left_out > 0);
    return read;
  });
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
