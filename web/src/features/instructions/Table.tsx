import { createSignal, For } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import type { SortState } from "../../shared/table/sort";
import { LinkButton } from "../../shared/ui/Button";
import { TAB_STOP, COLUMN_HEADS, COLUMNS, DEFAULT_SORT, INSTRUCTIONS_TABLE_KEY } from "./consts";
import { sortInstructions } from "./filter";
import { chooseOnKey } from "./rowKeys";
import { Author, Changed, StatusPill } from "./Marks";
import { ListTable } from "./ListTable";
import { ScopeLink } from "./Scope";
import type { Instruction } from "./types";
import styles from "./Instructions.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(INSTRUCTIONS_TABLE_KEY, COLUMNS);
const [sort, setSort] = createSignal<SortState | null>(DEFAULT_SORT);
const [marked, setMarked] = createSignal<number | null>(null);

/** Forgets the sort (the tests of the screen). */
export function resetInstructionsSort(): void {
  setSort(DEFAULT_SORT);
  setMarked(null);
}

/** The title of a row, the link that opens the instruction. */
function TitleLink(props: { row: Instruction; onChoose: (id: number) => void }) {
  return (
    <LinkButton
      title={t(I18N_KEYS.INSTR_OPEN_HINT)}
      onClick={(event) => {
        event.stopPropagation();
        props.onChoose(props.row.id);
      }}
    >
      {props.row.title}
    </LinkButton>
  );
}

/** One row of the table. A click marks it; a double click, Enter or Space on the row, or a click on
 * the title opens the instruction in its popup (the title is the link, like the name of a symbol in
 * other lists). */
function Row(props: {
  row: Instruction;
  chosen: boolean;
  onMark: (id: number) => void;
  onChoose: (id: number) => void;
}) {
  return (
    <tr
      class={props.chosen ? styles.selected : undefined}
      tabindex={TAB_STOP}
      aria-selected={props.chosen}
      onClick={() => props.onMark(props.row.id)}
      onDblClick={() => props.onChoose(props.row.id)}
      onKeyDown={(event) => chooseOnKey(event, () => props.onChoose(props.row.id))}
    >
      <td>
        <TitleLink row={props.row} onChoose={props.onChoose} />
      </td>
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
  bindSortToAddress(INSTRUCTIONS_TABLE_KEY, sort, setSort, DEFAULT_SORT);
  return (
    <ListTable
      label={t(I18N_KEYS.INSTR_TABLE_LABEL)}
      columns={columns}
      heads={COLUMN_HEADS}
      sort={sort()}
      onSort={setSort}
    >
      <For each={sortInstructions(props.rows, currentLanguage(), sort())}>
        {(row) => (
          <Row
            row={row}
            chosen={props.chosen === row.id || marked() === row.id}
            onMark={setMarked}
            onChoose={props.onChoose}
          />
        )}
      </For>
    </ListTable>
  );
}
