import { For, type JSX } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import type { TableColumns } from "../../shared/table/columns";
import { SortedTable } from "../../shared/table/SortedTable";
import { count, size, stamp } from "../projects/format";
import {
  SESSION_PROJECT_COLUMN,
  USAGE_SESSION_HEADS,
  USAGE_SESSIONS_SORT_KEY,
  USAGE_SESSIONS_TABLE_KEY,
  USAGE_TOOL_HEADS,
  USAGE_TOOLS_SORT_KEY,
  USAGE_TOOLS_TABLE_KEY,
} from "./consts";
import { projectName } from "./names";
import type { McpSessionUsage, McpToolUsage } from "./types";
import styles from "./Usage.module.css";

const toolColumns = createTableColumns(
  USAGE_TOOLS_TABLE_KEY,
  USAGE_TOOL_HEADS.map((head) => head.id),
);
const sessionColumns = createTableColumns(
  USAGE_SESSIONS_TABLE_KEY,
  USAGE_SESSION_HEADS.map((head) => head.id),
);

/** The value a tool has in a column, for the sort. */
function toolValue(tool: McpToolUsage, column: string): string | number | null {
  return tool[column as keyof McpToolUsage] ?? null;
}

/** The value a session has in a column, for the sort; a project is sorted by its name. */
function sessionValue(session: McpSessionUsage, column: string): string | number | null {
  if (column === SESSION_PROJECT_COLUMN) {
    return session.project === null ? null : projectName(session.project);
  }
  return session[column as keyof McpSessionUsage] ?? null;
}

/** What a table of the usage needs besides its rows. */
export interface TableSpec<Row> {
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey; number: boolean }[];
  valueOf: (row: Row, column: string) => string | number | null;
  sortKey: string;
  cells: (row: Row, language: string) => JSX.Element;
}

/** A sortable table of the usage: its rows in the order of the sort, each drawn by the spec. */
export function UsageTable<Row>(props: { spec: TableSpec<Row>; rows: readonly Row[] }) {
  const sorting = createSorting(() => props.rows, props.spec.valueOf, props.spec.sortKey);
  return (
    <div class={styles.wrap}>
      <SortedTable
        class={styles.table}
        columns={props.spec.columns}
        heads={props.spec.heads}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>
          {(row) => <tr>{props.spec.cells(row, currentLanguage())}</tr>}
        </For>
      </SortedTable>
    </div>
  );
}

/** A cell with a number or size, as the tables of the log write them. */
const Figure = (props: { children: JSX.Element }) => <td class={styles.num}>{props.children}</td>;

/** The cells of a tool. */
function toolCells(tool: McpToolUsage, language: string): JSX.Element {
  return (
    <>
      <td class={styles.mono} title={tool.tool}>
        {tool.tool}
      </td>
      <Figure>{count(tool.calls, language)}</Figure>
      <Figure>{count(tool.errors, language)}</Figure>
      <Figure>{size(tool.median_bytes, language)}</Figure>
      <Figure>{size(tool.high_bytes, language)}</Figure>
      <Figure>
        {t(I18N_KEYS.MCP_LOG_MS, { value: count(tool.median_duration_ms, language) })}
      </Figure>
    </>
  );
}

/** The cells of a session. */
function sessionCells(session: McpSessionUsage, language: string): JSX.Element {
  return (
    <>
      <td title={session.client}>{session.client}</td>
      <td>{session.project === null ? "" : projectName(session.project)}</td>
      <Figure>{stamp(session.first_ms, language)}</Figure>
      <Figure>{count(session.calls, language)}</Figure>
      <Figure>{count(session.errors, language)}</Figure>
      <Figure>{size(session.response_bytes, language)}</Figure>
      <Figure>{count(session.tools, language)}</Figure>
    </>
  );
}

/** The table of the tools that were called, with their counts and sizes. */
export const TOOLS_TABLE: TableSpec<McpToolUsage> = {
  columns: toolColumns,
  heads: USAGE_TOOL_HEADS,
  valueOf: toolValue,
  sortKey: USAGE_TOOLS_SORT_KEY,
  cells: toolCells,
};

/** The table of the newest sessions with their counts. */
export const SESSIONS_TABLE: TableSpec<McpSessionUsage> = {
  columns: sessionColumns,
  heads: USAGE_SESSION_HEADS,
  valueOf: sessionValue,
  sortKey: USAGE_SESSIONS_SORT_KEY,
  cells: sessionCells,
};
