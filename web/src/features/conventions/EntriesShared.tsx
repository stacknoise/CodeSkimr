import { For, Show, type JSX } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { TableColumns } from "../../shared/table/columns";
import type { SortState } from "../../shared/table/sort";
import { createSorting } from "../../shared/table/createSorting";
import { Button, LinkButton } from "../../shared/ui/Button";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { ListTable } from "../instructions/ListTable";
import { splitName } from "../change/names";
import { showInExplorer } from "../rules/jump";
import type { SymbolRef } from "../rules/types";
import { REMOVE_ICON } from "./consts";
import styles from "./BaselineEntries.module.css";

type Columns = TableColumns;

/** The sorting a table shell needs: the state, its setter and the sorted rows. */
export interface Sorting<T> {
  sort: () => SortState | null;
  setSort: (next: SortState | null) => void;
  sorted: () => T[];
}

/** A symbol name: a link into the explorer while the scan knows it, plain text otherwise
 * (only the name leads there). */
export function SymbolName(props: { project: number; name: string; symbol: SymbolRef | null }) {
  const short = () => splitName(props.name).short;
  return (
    <Show when={props.symbol} fallback={<span title={props.name}>{short()}</span>}>
      {(found) => (
        <LinkButton
          class={styles.nameLink}
          title={t(I18N_KEYS.CONVENTIONS_EXPLORER_HINT)}
          onClick={() => void showInExplorer(props.project, props.name, found())}
        >
          {short()}
        </LinkButton>
      )}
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

/** The button of a row: mark it for removal, or take the mark back. */
function MarkButton(props: {
  marked: boolean;
  saving: boolean;
  onToggle: (mark: boolean) => void;
}) {
  return (
    <Show
      when={props.marked}
      fallback={
        <Button
          icon
          disabled={props.saving}
          aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_REMOVE)}
          title={t(I18N_KEYS.CONVENTIONS_ENTRIES_REMOVE)}
          onClick={() => props.onToggle(true)}
        >
          <Icon name={REMOVE_ICON} />
        </Button>
      }
    >
      <Button small disabled={props.saving} onClick={() => props.onToggle(false)}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_UNDO)}
      </Button>
    </Show>
  );
}

/** A sortable table with widenable columns; the caller draws the rows. */
export function EntriesShell<T>(props: {
  columns: Columns;
  heads: readonly { id: string; label: MessageKey }[];
  label: string;
  sorting: Sorting<T>;
  row: (entry: T) => JSX.Element;
}) {
  return (
    <ListTable
      label={props.label}
      columns={props.columns}
      heads={props.heads}
      sort={props.sorting.sort()}
      onSort={props.sorting.setSort}
      classes={{ wrap: styles.wrap ?? "", table: styles.table ?? "" }}
    >
      <For each={props.sorting.sorted()}>{props.row}</For>
    </ListTable>
  );
}

/** What makes one table of entries differ from another: its columns, its sort values and its row. */
export interface EntriesSpec<T, Edit> {
  columns: Columns;
  heads: readonly { id: string; label: MessageKey }[];
  label: MessageKey;
  tableKey: string;
  valueOf: (entry: T, column: string) => string;
  Row: (props: { project: number; edit: Edit; entry: T; saving: boolean }) => JSX.Element;
}

/** The table of the entries that pass the filters: sortable, with columns that can be widened. */
export function EntriesTable<T, Edit>(props: {
  spec: EntriesSpec<T, Edit>;
  project: number;
  edit: Edit;
  rows: readonly T[];
  saving: boolean;
}) {
  const sorting = createSorting<T>(() => props.rows, props.spec.valueOf, props.spec.tableKey);
  return (
    <EntriesShell
      columns={props.spec.columns}
      heads={props.spec.heads}
      label={t(props.spec.label)}
      sorting={sorting}
      row={(entry) => (
        <props.spec.Row
          project={props.project}
          edit={props.edit}
          entry={entry}
          saving={props.saving}
        />
      )}
    />
  );
}

/** The cell of the state of a row. */
export function StateCell(props: { marked: boolean; done: boolean }) {
  return (
    <td>
      <StatePill marked={props.marked} done={props.done} />
    </td>
  );
}

/** The cell of the button of a row. */
export function ActionCell(props: {
  marked: boolean;
  saving: boolean;
  onToggle: (mark: boolean) => void;
}) {
  return (
    <td class={styles.actionCell}>
      <MarkButton marked={props.marked} saving={props.saving} onToggle={props.onToggle} />
    </td>
  );
}
