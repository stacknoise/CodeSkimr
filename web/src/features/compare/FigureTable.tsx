import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import type { SortState } from "../../shared/table/sort";
import { Pill } from "../../shared/ui/Pill";
import live from "../../shared/live/live.module.css";
import type { Mark } from "../../shared/live/changes";
import { cx } from "../../shared/ui/cx";
import { liveMarks } from "./compare";
import { figureKey, SIDE } from "./liveCompare";
import { FIGURE_COLUMNS, FIGURE_TABLE_KEY, METRIC_LABEL } from "./consts";
import {
  difference,
  differenceText,
  figureRows,
  figureText,
  sortFigures,
  type FigureRow,
} from "./figures";
import type { CompareAnswer } from "./types";
import styles from "./CompareScreen.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  FIGURE_TABLE_KEY,
  FIGURE_COLUMNS.map((column) => column.id),
);

/** The name of a metric: its text, or its id if the answer has a metric the screen does not know. */
function labelOf(id: string): string {
  const key = METRIC_LABEL[id];
  return key === undefined ? id : t(key);
}

const HEADS = [
  I18N_KEYS.SYMBOLCOMPARE_COLUMN_FIGURE,
  undefined,
  undefined,
  I18N_KEYS.SYMBOLCOMPARE_COLUMN_DIFFERENCE,
] as const;

/** The head text of a column: the figure and the difference have their own, a side is named by
 * the symbol it shows. */
function headOf(index: number, answer: CompareAnswer): string {
  const own = HEADS[index];
  if (own !== undefined) {
    return t(own);
  }
  const side = index === 1 ? answer.left : answer.right;
  return side.name ?? side.path;
}

function Difference(props: { value: number | null }) {
  return (
    <Show
      when={differenceText(props.value)}
      fallback={<span class={styles.dim}>{t(I18N_KEYS.SYMBOLCOMPARE_SAME)}</span>}
    >
      {(text) => <Pill>{text()}</Pill>}
    </Show>
  );
}

/** The value of a figure; a figure that the last scan changed glows. */
function FigureCell(props: { value: number | null; mark: Mark | undefined }) {
  return (
    <td class={cx(styles.figure, props.mark && live[props.mark])} data-mark={props.mark}>
      {figureText(props.value)}
    </td>
  );
}

/** The rows of the table: the figure, both values and their difference. */
function FigureRows(props: { rows: readonly FigureRow[] }) {
  return (
    <For each={props.rows}>
      {(row) => (
        <tr>
          <td class={styles.dim}>{labelOf(row.id)}</td>
          <FigureCell value={row.left} mark={liveMarks.of(figureKey(row.id, SIDE.left))} />
          <FigureCell value={row.right} mark={liveMarks.of(figureKey(row.id, SIDE.right))} />
          <td class={styles.figure}>
            <Difference value={difference(row)} />
          </td>
        </tr>
      )}
    </For>
  );
}

/** The key figures of both sides and their difference (right minus left), sortable and with
 * columns that can be pulled wider (mock 66). A place has no figures, so nothing is shown. */
export function FigureTable(props: { answer: CompareAnswer }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  bindSortToAddress(FIGURE_TABLE_KEY, sort, setSort);
  const rows = createMemo(() =>
    sortFigures(figureRows(props.answer), sort(), currentLanguage(), labelOf),
  );
  return (
    <Show when={rows().length > 0}>
      <div class={styles.card}>
        <table
          class={styles.table}
          {...columns.attrs()}
          aria-label={t(I18N_KEYS.SYMBOLCOMPARE_FIGURES)}
        >
          <ColumnWidths columns={columns} />
          <thead>
            <tr>
              <For each={FIGURE_COLUMNS}>
                {(column, index) => (
                  <SortHead
                    columns={columns}
                    id={column.id}
                    label={headOf(index(), props.answer)}
                    sort={sort()}
                    numeric={column.number}
                    numberClass={styles.figure}
                    onSort={setSort}
                  />
                )}
              </For>
            </tr>
          </thead>
          <tbody>
            <FigureRows rows={rows()} />
          </tbody>
        </table>
      </div>
    </Show>
  );
}
