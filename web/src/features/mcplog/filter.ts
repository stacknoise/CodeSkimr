import { compareValues, type SortState } from "../../shared/table/sort";
import { ALL, COLUMN } from "./consts";
import type { McpCall, McpFilter } from "./types";

/** The text of the parameters of a call, for the search. */
function paramsText(call: McpCall): string {
  return call.params === null || call.params === undefined ? "" : JSON.stringify(call.params);
}

/** Whether a call passes the filter: every given part must match; the search looks for a text in
 * the symbol, the tool and the parameters, ignoring case. */
export function passes(call: McpCall, filter: McpFilter): boolean {
  const wanted = filter.search.trim().toLowerCase();
  return (
    (filter.client === ALL || call.client === filter.client) &&
    (filter.tool === ALL || call.tool === filter.tool) &&
    (filter.project === ALL || String(call.project) === filter.project) &&
    (!filter.errorsOnly || call.code !== null) &&
    (wanted === "" ||
      [call.symbol ?? "", call.tool, paramsText(call)].some((text) =>
        text.toLowerCase().includes(wanted),
      ))
  );
}

/** The value of a call in a column. */
function valueOf(call: McpCall, column: string): string | number | null {
  switch (column) {
    case COLUMN.time:
      return call.at_ms;
    case COLUMN.client:
      return call.client;
    case COLUMN.tool:
      return call.tool;
    case COLUMN.project:
      return call.project;
    case COLUMN.symbol:
      return call.symbol;
    case COLUMN.duration:
      return call.duration_ms;
    case COLUMN.size:
      return call.response_bytes;
    case COLUMN.results:
      return call.result_count;
    default:
      return call.code ?? "";
  }
}

/** The calls in the order of a column; without a sort the newest call stays first. */
export function sortCalls(
  calls: readonly McpCall[],
  language: string,
  sort: SortState | null,
): McpCall[] {
  if (sort === null) {
    return [...calls];
  }
  return [...calls].sort((a, b) =>
    compareValues(valueOf(a, sort.column), valueOf(b, sort.column), sort.direction, language),
  );
}

/** The different texts of a column over `calls` (the choices of a filter). */
export function distinct(calls: readonly McpCall[], pick: (call: McpCall) => string): string[] {
  return [...new Set(calls.map(pick))];
}
