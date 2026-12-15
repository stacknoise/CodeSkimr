import { ESCAPE_KEY } from "../../shared/keys/consts";
import { createSignal, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { splitName } from "../change/names";
import type { BaselineEdit } from "./baselineEntries";
import { EntriesShell, ActionCell, StateCell, SymbolName } from "./EntriesShared";
import { entryKey, findingOf, stateOf } from "./baselineEntries";
import {
  ENTRIES_TABLE_KEY,
  ENTRY_COLUMN,
  ENTRY_COLUMNS,
  ENTRY_STATE,
  KEY,
  NOTE_LIMIT,
  type EntryColumn,
} from "./consts";
import type { BaselineEntry, ConventionsOut } from "./types";
import styles from "./BaselineEntries.module.css";
import { TextInput } from "../../shared/ui/TextInput";

const columns = createTableColumns(ENTRIES_TABLE_KEY, ENTRY_COLUMNS, true);

const HEADS: readonly { id: string; label: MessageKey }[] = [
  { id: ENTRY_COLUMN.rule, label: I18N_KEYS.CONVENTIONS_COL_RULE },
  { id: ENTRY_COLUMN.symbol, label: I18N_KEYS.CONVENTIONS_COL_SYMBOL },
  { id: ENTRY_COLUMN.owner, label: I18N_KEYS.CONVENTIONS_COL_OWNER },
  { id: ENTRY_COLUMN.path, label: I18N_KEYS.CONVENTIONS_COL_PATH },
  { id: ENTRY_COLUMN.state, label: I18N_KEYS.CONVENTIONS_ENTRIES_COL_STATE },
  { id: ENTRY_COLUMN.note, label: I18N_KEYS.CONVENTIONS_ENTRIES_COL_NOTE },
];

/** The name of the function of an entry: a link into the explorer while the last check still
 * finds it and the scan knows the function. */
function Name(props: { project: number; answer: ConventionsOut; entry: BaselineEntry }) {
  const ref = () => findingOf(props.answer, props.entry)?.symbol_ref ?? null;
  return <SymbolName project={props.project} name={props.entry.symbol} symbol={ref()} />;
}

/** The note of an entry: text, and an input after a double click that keeps the text on Enter or
 * when the focus leaves, and drops it on Escape. */
function Note(props: { edit: BaselineEdit; entry: BaselineEntry; saving: boolean }) {
  const [editing, setEditing] = createSignal(false);
  const finish = (value: string | null): void => {
    if (value !== null) props.edit.setNote(props.entry, value);
    setEditing(false);
  };
  return (
    <Show
      when={editing()}
      fallback={
        <span
          class={styles.note}
          title={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_HINT)}
          onDblClick={() => !props.saving && setEditing(true)}
        >
          {props.edit.noteOf(props.entry)}
        </span>
      }
    >
      <TextInput
        class={styles.noteInput}
        value={props.edit.noteOf(props.entry)}
        maxLength={NOTE_LIMIT}
        placeholder={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_PLACEHOLDER)}
        aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_LABEL, { symbol: props.entry.symbol })}
        ref={(el) => queueMicrotask(() => el.focus())}
        onBlur={(event) => finish(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === KEY.enter) finish(event.currentTarget.value);
          if (event.key === ESCAPE_KEY) {
            event.stopPropagation();
            finish(null);
          }
        }}
      />
    </Show>
  );
}

function Row(props: {
  project: number;
  answer: ConventionsOut;
  edit: BaselineEdit;
  entry: BaselineEntry;
  saving: boolean;
}) {
  const marked = () => props.edit.removed().has(entryKey(props.entry));
  return (
    <tr class={marked() ? styles.markedRow : undefined}>
      <td class={styles.mono}>{props.entry.rule}</td>
      <td class={styles.mono}>
        <Name project={props.project} answer={props.answer} entry={props.entry} />
      </td>
      <td class={styles.path} title={splitName(props.entry.symbol).owner}>
        {splitName(props.entry.symbol).owner}
      </td>
      <td class={styles.path} title={props.entry.path}>
        {props.entry.path}
      </td>
      <StateCell marked={marked()} done={stateOf(props.answer, props.entry) === ENTRY_STATE.done} />
      <td>
        <Note edit={props.edit} entry={props.entry} saving={props.saving} />
      </td>
      <ActionCell
        marked={marked()}
        saving={props.saving}
        onToggle={(mark) => props.edit.toggle(props.entry, mark)}
      />
    </tr>
  );
}

/** The table of the entries that pass the filters: sortable, with columns that can be widened. */
export function EntriesTable(props: {
  project: number;
  answer: ConventionsOut;
  edit: BaselineEdit;
  rows: readonly BaselineEntry[];
  saving: boolean;
}) {
  const sorting = createSorting<BaselineEntry>(
    () => props.rows,
    (entry, column) => valueOf(props.answer, entry, column),
    ENTRIES_TABLE_KEY,
  );
  return (
    <EntriesShell
      columns={columns}
      heads={HEADS}
      label={t(I18N_KEYS.CONVENTIONS_ENTRIES_TABLE_LABEL)}
      sorting={sorting}
      row={(entry) => (
        <Row
          project={props.project}
          answer={props.answer}
          edit={props.edit}
          entry={entry}
          saving={props.saving}
        />
      )}
    />
  );
}

/** The value of an entry in a column, for the sort. */
function valueOf(answer: ConventionsOut, entry: BaselineEntry, column: string): string {
  switch (column) {
    case ENTRY_COLUMN.symbol:
      return splitName(entry.symbol).short;
    case ENTRY_COLUMN.owner:
      return splitName(entry.symbol).owner;
    case ENTRY_COLUMN.path:
      return entry.path;
    case ENTRY_COLUMN.state:
      return stateOf(answer, entry);
    case ENTRY_COLUMN.note:
      return entry.note;
    default:
      return entry.rule;
  }
}
