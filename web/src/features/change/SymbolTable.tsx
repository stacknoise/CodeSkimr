import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { cx } from "../../shared/ui/cx";
import { Pill, type PillTone } from "../../shared/ui/Pill";
import { SCROLL_KEY_ATTRIBUTE } from "../../shared/navigation/consts";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { KindBadge } from "../explorer/KindBadge";
import {
  CAUSE,
  ROLE,
  ROW_ID_PREFIX,
  SCROLL_KEY,
  SCROLL_NEAREST,
  SYMBOL_COLUMNS,
  SYMBOL_TABLE_KEY,
  VISIBILITY_TEXT,
  OPEN_JOIN,
} from "./consts";
import { ChangeName, OwnerCell } from "./ChangeName";
import { changeRowKey, selectChangeRow } from "./change";
import { impactOrder, sortImpactBy } from "./order";
import { nextRow, openBridged, openOf, pillsOf, type OpenCounts } from "./rows";
import { SortHeads } from "../../shared/table/SortHeads";
import type { ImpactRow } from "./types";
import parts from "./Parts.module.css";
import styles from "./SymbolTable.module.css";

const columns = createTableColumns(
  SYMBOL_TABLE_KEY,
  SYMBOL_COLUMNS.map((column) => column.id),
);

/** The text of the visibility of a symbol, or a dash if the language has none. */
function visibilityText(visibility: string | null): string {
  const key = VISIBILITY_TEXT[visibility ?? ""];
  return key === undefined ? t(I18N_KEYS.SCAN_UNAVAILABLE) : t(key);
}

/** The text of the pill of open places: the sure ones, and the probable ones named apart. */
function scanOpenText(open: OpenCounts): string {
  if (open.certain === 0) {
    return t(I18N_KEYS.CHANGE_VIEW_STATE_OPEN_PROBABLE, { count: open.probable });
  }
  return open.probable === 0
    ? t(I18N_KEYS.CHANGE_VIEW_STATE_OPEN, { count: open.certain })
    : t(I18N_KEYS.CHANGE_VIEW_STATE_OPEN_SPLIT, {
        certain: open.certain,
        probable: open.probable,
      });
}

/** The text of the pill of open places with the places over a bridge rule named apart: they are
 * declared by the project and never count as sure or probable. */
function openText(open: OpenCounts, bridged: number): string {
  const bridgedText = t(I18N_KEYS.CHANGE_VIEW_STATE_OPEN_BRIDGED, { count: bridged });
  if (bridged === 0) {
    return scanOpenText(open);
  }
  return open.certain + open.probable === 0
    ? bridgedText
    : `${scanOpenText(open)}${OPEN_JOIN}${bridgedText}`;
}

/** The tone of the pill of the state: red for sure open places, yellow for probable ones, green
 * for all adapted; a cut list cannot promise that, so it stays neutral without open places. */
function stateTone(open: OpenCounts, bridged: number, cut: boolean): PillTone {
  if (open.certain > 0) {
    return TONE.bad;
  }
  if (open.probable > 0 || bridged > 0) {
    return TONE.warn;
  }
  return cut ? TONE.neutral : TONE.good;
}

/** The pill of the column "State": how many places are open (sure and probable apart), or that
 * all were adapted. */
function State(props: { row: ImpactRow }) {
  return (
    <Show
      when={props.row.impact}
      fallback={
        <Pill title={t(I18N_KEYS.CHANGE_VIEW_STATE_NONE_HINT)}>
          {t(I18N_KEYS.CHANGE_VIEW_STATE_NONE)}
        </Pill>
      }
    >
      {(impact) => {
        const open = () => openOf(impact());
        const bridged = () => openBridged(impact());
        const any = () => open().certain + open().probable + bridged() > 0;
        return (
          <Pill
            tone={stateTone(open(), bridged(), impact().usages.is_cut)}
            title={impact().usages.is_cut ? t(I18N_KEYS.CHANGE_VIEW_STATE_CUT_HINT) : ""}
          >
            {any() ? openText(open(), bridged()) : t(I18N_KEYS.CHANGE_VIEW_STATE_ADAPTED)}
          </Pill>
        );
      }}
    </Show>
  );
}

/** The cell of the usage count: the checklist's total, or for a change of the content alone the
 * number of direct usages in grey (for information), or a dash that says why there is no number. */
function UsagesCell(props: { row: ImpactRow }) {
  const info = () => props.row.contentUsages ?? null;
  return (
    <td
      class={cx(parts.number, props.row.impact === null && info() !== null && styles.informative)}
      title={usagesHint(props.row)}
    >
      {props.row.impact?.usages.total ?? info() ?? t(I18N_KEYS.SCAN_UNAVAILABLE)}
    </td>
  );
}

/** The tooltip of the usage cell: what the number is, or why there is none. */
function usagesHint(row: ImpactRow): string | undefined {
  if (row.impact !== null) {
    return undefined;
  }
  return t(
    row.contentUsages == null
      ? I18N_KEYS.CHANGE_VIEW_USAGES_NONE_HINT
      : I18N_KEYS.CHANGE_VIEW_USAGES_INFO_HINT,
  );
}

/** The cell of the symbol: the kind and the name. */
function SymbolCell(props: { row: ImpactRow }) {
  return (
    <td class={styles.symbol}>
      <ChangeName
        name={props.row.symbol.qualified_name}
        kind={props.row.symbol.kind}
        gone={props.row.cause === CAUSE.removed}
        lead={<KindBadge kind={props.row.symbol.kind} />}
      />
    </td>
  );
}

/** One row of the table; a click selects it. */
function SymbolRow(props: { row: ImpactRow }) {
  const selected = () => changeRowKey() === props.row.key;
  return (
    <tr
      id={`${ROW_ID_PREFIX}${props.row.key}`}
      aria-selected={selected()}
      class={selected() ? styles.selected : undefined}
      onClick={() => selectChangeRow(props.row.key)}
    >
      <td>
        <span class={styles.pills}>
          <For each={pillsOf(props.row)}>
            {(pill) => (
              <Pill tone={pill.tone} title={t(pill.hint)}>
                {t(pill.label)}
              </Pill>
            )}
          </For>
        </span>
      </td>
      <SymbolCell row={props.row} />
      <OwnerCell name={props.row.symbol.qualified_name} />
      <td class={styles.visibility}>{visibilityText(props.row.symbol.visibility)}</td>
      <UsagesCell row={props.row} />
      <td class={parts.number}>
        <State row={props.row} />
      </td>
    </tr>
  );
}

/** Moves the selection with the arrow keys, Home and End, and keeps the selected row in view. */
function moveSelection(event: KeyboardEvent, rows: readonly ImpactRow[]): void {
  const index = rows.findIndex((row) => row.key === changeRowKey());
  const next = nextRow(event.key, index, rows.length);
  const row = next === null ? undefined : rows[next];
  if (row !== undefined) {
    selectChangeRow(row.key);
    document.getElementById(`${ROW_ID_PREFIX}${row.key}`)?.scrollIntoView?.(SCROLL_NEAREST);
    event.preventDefault();
  }
}

/** The table of the symbols the difference removes, changes or adds, with the places that are
 * still open. It is one grid: the arrow keys move the selection (blueprint 15.4). */
export function SymbolTable(props: { rows: readonly ImpactRow[] }) {
  return (
    <div class={cx(parts.wrap, styles.scroll)} {...{ [SCROLL_KEY_ATTRIBUTE]: SCROLL_KEY.symbols }}>
      <table
        class={cx(parts.table, styles.table)}
        style={columns.style()}
        role={ROLE.grid}
        tabindex={0}
        aria-label={t(I18N_KEYS.CHANGE_VIEW_TABLE_LABEL)}
        aria-activedescendant={
          changeRowKey() === null ? undefined : `${ROW_ID_PREFIX}${changeRowKey()}`
        }
        onKeyDown={(event) => moveSelection(event, props.rows)}
      >
        <ColumnWidths columns={columns} />
        <thead>
          <SortHeads
            columns={columns}
            heads={SYMBOL_COLUMNS}
            sort={impactOrder()}
            onSort={sortImpactBy}
            numberClass={parts.number}
          />
        </thead>
        <tbody>
          <For each={props.rows}>{(row) => <SymbolRow row={row} />}</For>
        </tbody>
      </table>
    </div>
  );
}
