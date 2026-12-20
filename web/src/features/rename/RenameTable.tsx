import { createMemo, For, type JSX, Show } from "solid-js";
import { Code } from "../../shared/code/Code";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { cardNames } from "../usages/names";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { RENAME_COLUMN, RENAME_TABLE_KEY } from "./consts";
import { closeRename } from "./rename";
import type { Place } from "./types";
import { listValue, RENAME_ORDER, type ListRow } from "./order";
import styles from "./RenameDialog.module.css";

const HEADS: readonly { id: string; label: MessageKey; number?: boolean }[] = [
  { id: RENAME_COLUMN.symbol, label: I18N_KEYS.RENAME_COL_SYMBOL },
  { id: RENAME_COLUMN.symbolPath, label: I18N_KEYS.RENAME_COL_PATH },
  { id: RENAME_COLUMN.file, label: I18N_KEYS.RENAME_COL_FILE },
  { id: RENAME_COLUMN.line, label: I18N_KEYS.RENAME_COL_LINE, number: true },
  { id: RENAME_COLUMN.code, label: I18N_KEYS.RENAME_COL_CODE },
  { id: RENAME_COLUMN.kind, label: I18N_KEYS.RENAME_COL_KIND },
];

const IDS = HEADS.map((head) => head.id);

/** The columns of both lists: one set, so that widths, shown columns and order are the same. */
const COLUMNS = createTableColumns(RENAME_TABLE_KEY, IDS);

/** A row of a list with the badge it shows in the column "Kind". */
export interface ShownRow extends ListRow {
  /** The symbol that holds the place, for the jump to the explorer; `null` if there is none. */
  place: Place | null;
  badge: JSX.Element;
}

/** The symbol of a row as a link into the explorer (only the name navigates), or nothing. */
function SymbolCell(props: { place: Place | null }) {
  return (
    <td class={styles.symbol}>
      <Show when={props.place}>
        {(place) => (
          <ExplorerLink place={{ ...place(), layer: null }} onJump={closeRename}>
            {cardNames(place().qualified_name).member}
          </ExplorerLink>
        )}
      </Show>
    </td>
  );
}

/** One row: the file, the line, the code in the colours of its language and the badge. */
function TableRow(props: { row: ShownRow }) {
  return (
    <tr>
      <SymbolCell place={props.row.place} />
      <td class={styles.symbolPath} title={props.row.symbolPath}>
        {props.row.symbolPath}
      </td>
      <td class={styles.path} title={props.row.path}>
        {props.row.path}
      </td>
      <td class={styles.line}>{props.row.line}</td>
      <td class={styles.codeCell}>
        <Code
          path={props.row.path}
          text={props.row.code}
          class={styles.code}
          title={props.row.code}
        />
      </td>
      <td>{props.row.badge}</td>
    </tr>
  );
}

/** The number of lines of the kind of the row at `index` if the row opens a group: the list keeps
 * the order of the answer and the row is the first of its kind. */
function groupHead(
  groups: Record<string, number> | undefined,
  sort: SortState | null,
  rows: readonly ShownRow[],
  index: number,
): number | undefined {
  const kind = rows[index]?.kind;
  if (groups === undefined || sort !== null || kind === undefined) {
    return undefined;
  }
  return index === 0 || rows[index - 1]?.kind !== kind ? groups[kind] : undefined;
}

/** The head of a group: the kind and how many lines it has. */
function GroupHead(props: { kind: string; count: number }) {
  return (
    <tr>
      <th class={styles.groupHead} colSpan={HEADS.length} scope="colgroup">
        {t(I18N_KEYS.RENAME_GROUP_HEAD, { kind: props.kind, count: props.count })}
      </th>
    </tr>
  );
}

/** One of the two lists of the dialog as a table: sortable by every head, with a handle for the
 * width of every column, and the code of every row in the syntax colours of its file. */
export function RenameTable(props: {
  side: keyof typeof RENAME_ORDER;
  label: string;
  rows: ShownRow[];
  /** How many lines each kind has, by the text of the badge. With it, the rows come under a head
   * for each kind, as long as the list keeps the order of the answer. */
  groups?: Record<string, number>;
}) {
  const [order, sortBy] = RENAME_ORDER[props.side];
  const grid = COLUMNS;
  const sorted = createMemo(() => sortedBy(props.rows, order(), listValue, currentLanguage()));
  return (
    <div class={styles.tableScroll}>
      <table class={styles.table} {...grid.attrs()} aria-label={props.label}>
        <ColumnWidths columns={grid} />
        <thead>
          <SortHeads
            columns={grid}
            heads={HEADS}
            sort={order()}
            onSort={sortBy}
            numberClass={styles.line}
          />
        </thead>
        <tbody>
          <For each={sorted()}>
            {(row, index) => (
              <>
                <Show when={groupHead(props.groups, order(), sorted(), index())}>
                  {(count) => <GroupHead kind={row.kind} count={count()} />}
                </Show>
                <TableRow row={row} />
              </>
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}
