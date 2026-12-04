import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { splitName } from "../change/names";
import { EntriesShell, ActionCell, StateCell, SymbolName } from "./EntriesShared";
import { heldKey, type HeldEdit } from "./heldEntries";
import { ENTRY_STATE, HELD_COLUMN, HELD_COLUMNS, HELD_TABLE_KEY, type HeldColumn } from "./consts";
import type { HeldEntry } from "./types";
import styles from "./BaselineEntries.module.css";

const columns = createTableColumns(HELD_TABLE_KEY, HELD_COLUMNS, true);

const HEADS: readonly { id: string; label: MessageKey }[] = [
  { id: HELD_COLUMN.rule, label: I18N_KEYS.CONVENTIONS_COL_RULE },
  { id: HELD_COLUMN.from, label: I18N_KEYS.CONVENTIONS_ENTRIES_COL_FROM },
  { id: HELD_COLUMN.to, label: I18N_KEYS.CONVENTIONS_ENTRIES_COL_TO },
  { id: HELD_COLUMN.state, label: I18N_KEYS.CONVENTIONS_ENTRIES_COL_STATE },
];

function Row(props: { project: number; edit: HeldEdit; entry: HeldEntry; saving: boolean }) {
  const marked = () => props.edit.removed().has(heldKey(props.entry));
  return (
    <tr class={marked() ? styles.markedRow : undefined}>
      <td class={styles.mono} title={props.entry.rule}>
        {props.entry.rule}
      </td>
      <td class={styles.mono}>
        <SymbolName
          project={props.project}
          name={props.entry.from}
          symbol={props.entry.from_symbol}
        />
      </td>
      <td class={styles.mono}>
        <SymbolName project={props.project} name={props.entry.to} symbol={props.entry.to_symbol} />
      </td>
      <StateCell marked={marked()} done={props.entry.done} />
      <ActionCell
        marked={marked()}
        saving={props.saving}
        onToggle={(mark) => props.edit.toggle(props.entry, mark)}
      />
    </tr>
  );
}

/** The value of a held violation in a column, for the sort. */
function valueOf(entry: HeldEntry, column: string): string {
  switch (column) {
    case HELD_COLUMN.from:
      return splitName(entry.from).short;
    case HELD_COLUMN.to:
      return splitName(entry.to).short;
    case HELD_COLUMN.state:
      return entry.done ? ENTRY_STATE.done : ENTRY_STATE.open;
    default:
      return entry.rule;
  }
}

/** The table of the held violations that pass the filters. */
export function HeldTable(props: {
  project: number;
  edit: HeldEdit;
  rows: readonly HeldEntry[];
  saving: boolean;
}) {
  const sorting = createSorting<HeldEntry>(() => props.rows, valueOf, HELD_TABLE_KEY);
  return (
    <EntriesShell
      columns={columns}
      heads={HEADS}
      label={t(I18N_KEYS.CONVENTIONS_ENTRIES_HELD_TABLE_LABEL)}
      sorting={sorting}
      row={(entry) => (
        <Row project={props.project} edit={props.edit} entry={entry} saving={props.saving} />
      )}
    />
  );
}
