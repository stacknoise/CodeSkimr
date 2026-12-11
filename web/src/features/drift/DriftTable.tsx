import { For } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { sortedBy } from "../../shared/table/sort";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { Pill, type PillTone } from "../../shared/ui/Pill";
import { count } from "../projects/format";
import { COLUMN, COLUMNS, DRIFT_TABLE_KEY, FIGURE_NAME, VERDICT_PILL } from "./consts";
import type { Row } from "./types";
import { createSignal } from "solid-js";
import styles from "./DriftScreen.module.css";

const columns = createTableColumns(
  DRIFT_TABLE_KEY,
  COLUMNS.map((column) => column.id),
);

/** The value of a row in a column, for the sort; a missing figure comes last. */
function valueOf(row: Row, column: string): string | number | null {
  switch (column) {
    case COLUMN.now:
      return row.now;
    case COLUMN.month:
      return row.days_30;
    case COLUMN.half:
      return row.days_180;
    case COLUMN.verdict:
      return row.verdict;
    default:
      return t(FIGURE_NAME[row.figure] as MessageKey);
  }
}

function Figure(props: { value: number | null }) {
  return (
    <>
      {props.value === null
        ? t(I18N_KEYS.STATS_VALUE_MISSING)
        : count(props.value, currentLanguage())}
    </>
  );
}

function DriftRow(props: { row: Row }) {
  return (
    <tr>
      <td>{t(FIGURE_NAME[props.row.figure] as MessageKey)}</td>
      <td>
        <Figure value={props.row.now} />
      </td>
      <td>
        <Figure value={props.row.days_30} />
      </td>
      <td>
        <Figure value={props.row.days_180} />
      </td>
      <td>
        <Pill tone={VERDICT_PILL[props.row.verdict].tone as PillTone}>
          {t(VERDICT_PILL[props.row.verdict].text as MessageKey)}
        </Pill>
      </td>
    </tr>
  );
}

/** The table under the charts: each figure now, 30 days ago and 6 months ago, with the verdict. */
export function DriftTable(props: { rows: readonly Row[] }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const shown = () => sortedBy([...props.rows], sort(), valueOf, currentLanguage());
  return (
    <table class={styles.table} {...columns.attrs()} aria-label={t(I18N_KEYS.DRIFT_TABLE_LABEL)}>
      <ColumnWidths columns={columns} />
      <thead>
        <tr>
          <For each={COLUMNS}>
            {(column) => (
              <SortHead
                columns={columns}
                id={column.id}
                label={t(column.label)}
                sort={sort()}
                numeric={column.number}
                onSort={setSort}
              />
            )}
          </For>
        </tr>
      </thead>
      <tbody>
        <For each={shown()}>{(row) => <DriftRow row={row} />}</For>
      </tbody>
    </table>
  );
}
