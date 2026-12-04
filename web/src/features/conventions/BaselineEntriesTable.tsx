import { createSignal, For, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { Button, LinkButton } from "../../shared/ui/Button";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { splitName } from "../change/names";
import { showInExplorer } from "../rules/jump";
import type { BaselineEdit } from "./baselineEntries";
import { entryKey, findingOf, stateOf } from "./baselineEntries";
import {
  ENTRIES_TABLE_KEY,
  ENTRY_COLUMN,
  ENTRY_COLUMNS,
  ENTRY_STATE,
  KEY,
  NOTE_LIMIT,
  REMOVE_ICON,
  type EntryColumn,
} from "./consts";
import type { BaselineEntry, ConventionsOut } from "./types";
import styles from "./BaselineEntries.module.css";

const columns = createTableColumns(ENTRIES_TABLE_KEY, ENTRY_COLUMNS, true);

const HEADS: readonly (readonly [EntryColumn, MessageKey])[] = [
  [ENTRY_COLUMN.rule, I18N_KEYS.CONVENTIONS_COL_RULE],
  [ENTRY_COLUMN.symbol, I18N_KEYS.CONVENTIONS_COL_SYMBOL],
  [ENTRY_COLUMN.path, I18N_KEYS.CONVENTIONS_COL_PATH],
  [ENTRY_COLUMN.state, I18N_KEYS.CONVENTIONS_ENTRIES_COL_STATE],
  [ENTRY_COLUMN.note, I18N_KEYS.CONVENTIONS_ENTRIES_COL_NOTE],
];

/** The name of the function of an entry: a link into the explorer while the last check still
 * finds it and the scan knows the function, plain text otherwise (only the name leads there). */
function Name(props: { project: number; answer: ConventionsOut; entry: BaselineEntry }) {
  const finding = () => findingOf(props.answer, props.entry);
  const ref = () => finding()?.symbol_ref ?? null;
  const short = () => splitName(props.entry.symbol).short;
  return (
    <Show when={ref()} fallback={<span title={props.entry.symbol}>{short()}</span>}>
      {(found) => (
        <LinkButton
          class={styles.nameLink}
          title={t(I18N_KEYS.CONVENTIONS_EXPLORER_HINT)}
          onClick={() => void showInExplorer(props.project, props.entry.symbol, found())}
        >
          {short()}
        </LinkButton>
      )}
    </Show>
  );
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
      <input
        class={styles.noteInput}
        value={props.edit.noteOf(props.entry)}
        maxLength={NOTE_LIMIT}
        placeholder={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_PLACEHOLDER)}
        aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_LABEL, { symbol: props.entry.symbol })}
        ref={(el) => queueMicrotask(() => el.focus())}
        onBlur={(event) => finish(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === KEY.enter) finish(event.currentTarget.value);
          if (event.key === KEY.escape) {
            event.stopPropagation();
            finish(null);
          }
        }}
      />
    </Show>
  );
}

/** The button of a row: mark it for removal, or take the mark back. */
function RowButton(props: { edit: BaselineEdit; entry: BaselineEntry; saving: boolean }) {
  const marked = () => props.edit.removed().has(entryKey(props.entry));
  return (
    <Show
      when={marked()}
      fallback={
        <Button
          icon
          disabled={props.saving}
          aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_REMOVE)}
          title={t(I18N_KEYS.CONVENTIONS_ENTRIES_REMOVE)}
          onClick={() => props.edit.toggle(props.entry, true)}
        >
          <Icon name={REMOVE_ICON} />
        </Button>
      }
    >
      <Button small disabled={props.saving} onClick={() => props.edit.toggle(props.entry, false)}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_UNDO)}
      </Button>
    </Show>
  );
}

/** The pill of the state of an entry. */
function StatePill(props: { marked: boolean; done: boolean }) {
  const key = (): MessageKey =>
    props.marked
      ? I18N_KEYS.CONVENTIONS_ENTRIES_STATE_REMOVED
      : props.done
        ? I18N_KEYS.CONVENTIONS_ENTRIES_STATE_DONE
        : I18N_KEYS.CONVENTIONS_ENTRIES_STATE_OPEN;
  const tone = () => (props.marked ? TONE.bad : props.done ? TONE.good : TONE.warn);
  return (
    <Pill tone={tone()} compact>
      {t(key())}
    </Pill>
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
      <td class={styles.path} title={props.entry.path}>
        {props.entry.path}
      </td>
      <td>
        <StatePill
          marked={marked()}
          done={stateOf(props.answer, props.entry) === ENTRY_STATE.done}
        />
      </td>
      <td>
        <Note edit={props.edit} entry={props.entry} saving={props.saving} />
      </td>
      <td class={styles.actionCell}>
        <RowButton edit={props.edit} entry={props.entry} saving={props.saving} />
      </td>
    </tr>
  );
}

/** The head row: every column sorts when pressed and has a handle for its width. */
function Heads(props: {
  sorting: { sort: () => SortState | null; setSort: (next: SortState | null) => void };
}) {
  return (
    <tr>
      <For each={HEADS}>
        {([id, label]) => (
          <SortHead
            columns={columns}
            id={id}
            label={t(label)}
            sort={props.sorting.sort()}
            numeric={false}
            onSort={props.sorting.setSort}
          />
        )}
      </For>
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
    <div class={styles.wrap}>
      <table
        class={styles.table}
        {...columns.attrs()}
        aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <thead>
          <Heads sorting={sorting} />
        </thead>
        <tbody>
          <For each={sorting.sorted()}>
            {(entry) => (
              <Row
                project={props.project}
                answer={props.answer}
                edit={props.edit}
                entry={entry}
                saving={props.saving}
              />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The value of an entry in a column, for the sort. */
function valueOf(answer: ConventionsOut, entry: BaselineEntry, column: string): string {
  switch (column) {
    case ENTRY_COLUMN.symbol:
      return splitName(entry.symbol).short;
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
