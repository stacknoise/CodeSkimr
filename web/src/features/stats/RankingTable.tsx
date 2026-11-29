// explorer-jump: a row opens the symbol in the explorer through onOpen of the screen
import { createEffect, For, Match, Show, Switch } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { createTableColumns, type TableColumns } from "../../shared/table/columns";
import { ColumnWidths, RestHead, ResizableTh } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { KindBadge } from "../explorer/KindBadge";
import { count } from "../projects/format";
import {
  ASSESSMENTS,
  OPEN_ARROW,
  RANKING_COLUMNS,
  RATING_POOR,
  REASON_TEXT,
  SCROLL_NEAREST,
  STATS_COLUMN,
  STATS_TABLE_KEY_PREFIX,
  TAB,
} from "./consts";
import { sortedRows } from "./order";
import { sortStats, statsSort } from "./stats";
import { mostUsages } from "./geometry";
import type { RankingName, Row } from "./types";
import { KeepButton } from "./KeepButton";
import { UsageBar } from "./UsageBar";
import styles from "./RankingTable.module.css";

function number(value: number | null): string {
  return value === null ? t(I18N_KEYS.STATS_VALUE_MISSING) : count(value, currentLanguage());
}

/** The usages of a row as text: "28 certain, up to 73", or only the certain ones if all are. */
export function usageText(row: Row): string {
  const args = { certain: row.certain, total: row.total };
  return t(
    row.total > row.certain ? I18N_KEYS.STATS_USAGE_PAIR : I18N_KEYS.STATS_USAGE_CERTAIN,
    args,
  );
}

function reasonText(row: Row): string {
  return row.reason === null ? t(I18N_KEYS.STATS_VALUE_MISSING) : t(REASON_TEXT[row.reason]);
}

/** The pill with the assessment of a row without usages. */
export function AssessmentPill(props: { row: Row }) {
  const found = () => ASSESSMENTS.find((entry) => entry.id === props.row.assessment);
  return (
    <Show when={found()}>
      {(entry) => (
        <span title={t(entry().label)}>
          <Pill tone={entry().tone}>{t(entry().short)}</Pill>
        </span>
      )}
    </Show>
  );
}

/** The value cells of a row, which depend on the ranking. */
function Values(props: { row: Row; ranking: RankingName; most: number }) {
  const complexity = () => (
    <td class={cx(styles.number, props.row.complexity_rating === RATING_POOR && styles.poor)}>
      {number(props.row.complexity)}
    </td>
  );
  return (
    <Switch>
      <Match when={props.ranking === TAB.mostUsed}>
        <td class={styles.usage}>
          <UsageBar row={props.row} most={props.most} />
          <span>{usageText(props.row)}</span>
        </td>
      </Match>
      <Match when={props.ranking === TAB.unused}>
        <td>
          <AssessmentPill row={props.row} />
        </td>
        <td>{reasonText(props.row)}</td>
      </Match>
      <Match when={props.ranking === TAB.complexity}>
        {complexity()}
        <td class={styles.number}>{number(props.row.loc)}</td>
      </Match>
      <Match when={props.ranking === TAB.size}>
        <td class={styles.number}>{number(props.row.loc)}</td>
        {complexity()}
      </Match>
      <Match when={props.ranking === TAB.coupling}>
        <td class={styles.number}>{number(props.row.efferent)}</td>
        <td class={styles.number}>{number(props.row.afferent)}</td>
      </Match>
    </Switch>
  );
}

/** Keeps a row in view while it is selected: the arrow keys move the selection, not the page.
 * Returns the `ref` of the row. */
function useInView(selected: () => boolean): (row: HTMLTableRowElement) => void {
  let line: HTMLTableRowElement | undefined;
  createEffect(() => {
    if (selected()) {
      line?.scrollIntoView?.(SCROLL_NEAREST);
    }
  });
  return (row) => {
    line = row;
  };
}

/** The cell with the arrow that opens the symbol in the explorer. */
function OpenCell(props: { row: Row; onOpen: (row: Row) => void }) {
  return (
    <td class={styles.go}>
      <button
        type="button"
        aria-label={t(I18N_KEYS.STATS_OPEN_EXPLORER_ROW, { name: props.row.name })}
        onClick={() => props.onOpen(props.row)}
      >
        {OPEN_ARROW}
      </button>
    </td>
  );
}

/** The cell of the symbol: its kind and its short name as a button that opens it in the explorer
 * (UI principle: the name of a symbol leads there; the file is the next column). */
function NameCell(props: { row: Row; onOpen: (row: Row) => void }) {
  return (
    <td class={styles.name}>
      <KindBadge kind={props.row.kind} />{" "}
      <button
        type="button"
        class={styles.nameLink}
        title={t(I18N_KEYS.STATS_OPEN_EXPLORER_ROW, { name: props.row.qualified_name })}
        onClick={(event) => {
          event.stopPropagation();
          props.onOpen(props.row);
        }}
      >
        {props.row.name}
      </button>
    </td>
  );
}

function TableRow(props: {
  row: Row;
  rank: number;
  ranking: RankingName;
  most: number;
  selected: boolean;
  keep: KeepTarget;
  onSelect: (row: Row) => void;
  onOpen: (row: Row) => void;
}) {
  const line = useInView(() => props.selected);
  return (
    <tr
      ref={line}
      class={cx(props.selected && styles.selected)}
      aria-current={props.selected}
      onClick={() => props.onSelect(props.row)}
      onDblClick={() => props.onOpen(props.row)}
    >
      <td class={styles.rank}>{props.rank}</td>
      <NameCell row={props.row} onOpen={props.onOpen} />
      <td class={styles.path} title={props.row.path}>
        {props.row.path}
      </td>
      <Values row={props.row} ranking={props.ranking} most={props.most} />
      <Show when={props.ranking === TAB.unused}>
        <KeepButton row={props.row} project={props.keep.project} editable={props.keep.editable} />
      </Show>
      <OpenCell row={props.row} onOpen={props.onOpen} />
    </tr>
  );
}

/** Where "Keep on purpose" writes to: the project, and whether it has a project file. */
export interface KeepTarget {
  project: number;
  editable: boolean;
}

/** The columns of every ranking, with the widths kept apart for each. */
const columnsOf = Object.fromEntries(
  Object.entries(RANKING_COLUMNS).map(([ranking, heads]) => [
    ranking,
    createTableColumns(STATS_TABLE_KEY_PREFIX + ranking, [
      STATS_COLUMN.rank,
      ...heads.map((head) => head.id),
      ...(ranking === TAB.unused ? [STATS_COLUMN.keep] : []),
      STATS_COLUMN.open,
    ]),
  ]),
);

/** A head without a text over a column of buttons or of the position: it has the handle only. */
function PlainHead(props: { columns: TableColumns; id: string; name: MessageKey }) {
  return (
    <ResizableTh columns={props.columns} id={props.id} name={t(props.name)}>
      {" "}
    </ResizableTh>
  );
}

/** The header row of a ranking: the columns with a value sort when they are pressed, every column
 * has a handle for its width. */
function Head(props: { ranking: RankingName }) {
  const columns = () => columnsOf[props.ranking]!;
  return (
    <thead>
      <tr>
        <PlainHead columns={columns()} id={STATS_COLUMN.rank} name={I18N_KEYS.STATS_COLUMN_RANK} />
        <For each={RANKING_COLUMNS[props.ranking]}>
          {(head) => (
            <SortHead
              columns={columns()}
              id={head.id}
              label={t(head.label)}
              sort={statsSort()}
              numeric={head.number}
              onSort={sortStats}
            />
          )}
        </For>
        <Show when={props.ranking === TAB.unused}>
          <PlainHead
            columns={columns()}
            id={STATS_COLUMN.keep}
            name={I18N_KEYS.STATS_COLUMN_KEEP}
          />
        </Show>
        <PlainHead columns={columns()} id={STATS_COLUMN.open} name={I18N_KEYS.STATS_COLUMN_OPEN} />
        <RestHead columns={columns()} />
      </tr>
    </thead>
  );
}

/** The table of a ranking. A click selects a row, a double click or its arrow opens the symbol in
 * the explorer. */
export function RankingTable(props: {
  ranking: RankingName;
  rows: Row[];
  selected: number | null;
  keep: KeepTarget;
  onSelect: (row: Row) => void;
  onOpen: (row: Row) => void;
}) {
  const most = () => mostUsages(props.rows);
  const shown = () => sortedRows(props.rows, statsSort());
  const columns = () => columnsOf[props.ranking]!;
  return (
    <table
      class={styles.table}
      style={columns().style()}
      aria-label={t(I18N_KEYS.STATS_TABLE_LABEL)}
    >
      <ColumnWidths columns={columns()} />
      <Head ranking={props.ranking} />
      <tbody>
        <For each={shown()}>
          {(row) => (
            <TableRow
              row={row}
              rank={props.rows.indexOf(row) + 1}
              ranking={props.ranking}
              most={most()}
              selected={row.id === props.selected}
              keep={props.keep}
              onSelect={props.onSelect}
              onOpen={props.onOpen}
            />
          )}
        </For>
      </tbody>
    </table>
  );
}
