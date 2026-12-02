import { createSignal, For } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHeads } from "../../shared/table/SortHeads";
import {
  CHOOSE_KEYS,
  TAB_STOP,
  COLUMN_HEADS,
  COLUMNS,
  DEFAULT_SORT,
  INSTRUCTIONS_TABLE_KEY,
} from "./consts";
import { sortInstructions } from "./filter";
import { Author, Changed, StatusPill } from "./Marks";
import { ScopeLink } from "./Scope";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";

const columns = createTableColumns(INSTRUCTIONS_TABLE_KEY, COLUMNS);
const [sort, setSort] = createSignal<SortState | null>(DEFAULT_SORT);

/** Forgets the sort (the tests of the screen). */
export function resetInstructionsSort(): void {
  setSort(DEFAULT_SORT);
}

/** One row of the table; pressing it chooses the instruction. */
function Row(props: { row: Instruction; chosen: boolean; onChoose: (id: number) => void }) {
  return (
    <tr
      class={props.chosen ? styles.selected : undefined}
      tabindex={TAB_STOP}
      aria-selected={props.chosen}
      onClick={() => props.onChoose(props.row.id)}
      onKeyDown={(event) => {
        if (event.target === event.currentTarget && CHOOSE_KEYS.includes(event.key)) {
          event.preventDefault();
          props.onChoose(props.row.id);
        }
      }}
    >
      <td title={props.row.title}>{props.row.title}</td>
      <td>
        <ScopeLink scope={props.row.scope} />
      </td>
      <td>
        <Author row={props.row} />
      </td>
      <td>
        <StatusPill row={props.row} />
      </td>
      <td class={styles.when}>
        <Changed row={props.row} />
      </td>
    </tr>
  );
}

/** The table of the instructions: sortable by every head, with a handle for the width of every
 * column, left aligned (`shared/table`). */
export function InstructionTable(props: {
  rows: readonly Instruction[];
  chosen: number | null;
  onChoose: (id: number) => void;
}) {
  return (
    <div class={styles.wrap}>
      <table
        class={styles.table}
        style={columns.style()}
        aria-label={t(I18N_KEYS.INSTR_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <thead>
          <SortHeads columns={columns} heads={COLUMN_HEADS} sort={sort()} onSort={setSort} />
        </thead>
        <tbody>
          <For each={sortInstructions(props.rows, currentLanguage(), sort())}>
            {(row) => <Row row={row} chosen={props.chosen === row.id} onChoose={props.onChoose} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}
