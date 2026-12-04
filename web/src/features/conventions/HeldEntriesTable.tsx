import { For, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import type { SortState } from "../../shared/table/sort";
import { Button, LinkButton } from "../../shared/ui/Button";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { splitName } from "../change/names";
import { showInExplorer } from "../rules/jump";
import type { SymbolRef } from "../rules/types";
import { heldKey, type HeldEdit } from "./heldEntries";
import {
  ENTRY_STATE,
  HELD_COLUMN,
  HELD_COLUMNS,
  HELD_TABLE_KEY,
  REMOVE_ICON,
  type HeldColumn,
} from "./consts";
import type { HeldEntry } from "./types";
import styles from "./BaselineEntries.module.css";

const columns = createTableColumns(HELD_TABLE_KEY, HELD_COLUMNS, true);

const HEADS: readonly (readonly [HeldColumn, MessageKey])[] = [
  [HELD_COLUMN.rule, I18N_KEYS.CONVENTIONS_COL_RULE],
  [HELD_COLUMN.from, I18N_KEYS.CONVENTIONS_ENTRIES_COL_FROM],
  [HELD_COLUMN.to, I18N_KEYS.CONVENTIONS_ENTRIES_COL_TO],
  [HELD_COLUMN.state, I18N_KEYS.CONVENTIONS_ENTRIES_COL_STATE],
];

/** A symbol name: a link into the explorer while the newest scan knows it, plain text otherwise
 * (only the name leads there). */
function Name(props: { project: number; name: string; symbol: SymbolRef | null }) {
  return (
    <Show
      when={props.symbol}
      fallback={<span title={props.name}>{splitName(props.name).short}</span>}
    >
      {(found) => (
        <LinkButton
          class={styles.nameLink}
          title={t(I18N_KEYS.CONVENTIONS_EXPLORER_HINT)}
          onClick={() => void showInExplorer(props.project, props.name, found())}
        >
          {splitName(props.name).short}
        </LinkButton>
      )}
    </Show>
  );
}

/** The pill of the state of a held violation. */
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

/** The button of a row: mark it for removal, or take the mark back. */
function RowButton(props: { edit: HeldEdit; entry: HeldEntry; saving: boolean }) {
  const marked = () => props.edit.removed().has(heldKey(props.entry));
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

function Row(props: { project: number; edit: HeldEdit; entry: HeldEntry; saving: boolean }) {
  const marked = () => props.edit.removed().has(heldKey(props.entry));
  return (
    <tr class={marked() ? styles.markedRow : undefined}>
      <td class={styles.mono} title={props.entry.rule}>
        {props.entry.rule}
      </td>
      <td class={styles.mono}>
        <Name project={props.project} name={props.entry.from} symbol={props.entry.from_symbol} />
      </td>
      <td class={styles.mono}>
        <Name project={props.project} name={props.entry.to} symbol={props.entry.to_symbol} />
      </td>
      <td>
        <StatePill marked={marked()} done={props.entry.done} />
      </td>
      <td class={styles.actionCell}>
        <RowButton edit={props.edit} entry={props.entry} saving={props.saving} />
      </td>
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

/** The table of the held violations that pass the filters. */
export function HeldTable(props: {
  project: number;
  edit: HeldEdit;
  rows: readonly HeldEntry[];
  saving: boolean;
}) {
  const sorting = createSorting<HeldEntry>(() => props.rows, valueOf, HELD_TABLE_KEY);
  return (
    <div class={styles.wrap}>
      <table
        class={styles.table}
        {...columns.attrs()}
        aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_HELD_TABLE_LABEL)}
      >
        <ColumnWidths columns={columns} />
        <thead>
          <Heads sorting={sorting} />
        </thead>
        <tbody>
          <For each={sorting.sorted()}>
            {(entry) => (
              <Row project={props.project} edit={props.edit} entry={entry} saving={props.saving} />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}
