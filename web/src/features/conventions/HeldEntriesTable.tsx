import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { splitName } from "../change/names";
import { ActionCell, StateCell, SymbolName, type EntriesSpec } from "./EntriesShared";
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

/** The columns, the sort and the row of this table. */
export const heldSpec: EntriesSpec<HeldEntry, HeldEdit> = {
  columns,
  heads: HEADS,
  label: I18N_KEYS.CONVENTIONS_ENTRIES_HELD_TABLE_LABEL,
  tableKey: HELD_TABLE_KEY,
  valueOf,
  Row,
};
