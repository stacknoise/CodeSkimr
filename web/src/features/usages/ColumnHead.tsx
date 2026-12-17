import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { ColumnGrip } from "../../shared/table/ColumnGrip";
import { ColumnsMenu } from "../../shared/table/ColumnsMenu";
import { SORT_MARK } from "../../shared/table/consts";
import { pressSort } from "../../shared/table/sort";
import { BareButton } from "../../shared/ui/Button";
import { onExportPage } from "../../shared/ui/exportPage";
import { columnWidths, gridColumns, hitLayout, resetColumnWidths, shownColumns } from "./columns";
import { widestCell } from "./fit";
import { HIT_COLUMNS } from "./consts";
import { hitSort, setHitSort } from "./usages";
import styles from "./HitList.module.css";

/** The mark of the sort in the head of a column, empty while another column sorts the list. */
function sortMark(id: string): string {
  const sort = hitSort();
  return sort?.column === id ? ` ${SORT_MARK[sort.direction]}` : "";
}

/** The names of all columns, shown or not, by id: what the menu of the columns lists. */
export function columnNames(): Map<string, string> {
  return new Map(HIT_COLUMNS.map((column) => [column.id, t(column.label)]));
}

/** Whether a column is the last one that is shown: the gear of the column menu stands in its head. */
const isLast = (index: number): boolean => index === shownColumns().length - 1;

/** The labels of the columns of the hit list; a press sorts the list by the column, and every
 * column can be widened and narrowed. */
export function ColumnHead() {
  return (
    <div class={styles.columns} style={{ "grid-template-columns": gridColumns() }}>
      <For each={shownColumns()}>
        {(column, index) => (
          <span class={`${styles.cell} ${isLast(index()) ? styles.gearHost : ""}`}>
            <BareButton
              class={styles.sortHead}
              onClick={() => setHitSort(pressSort(hitSort(), column.id, false))}
            >
              {t(column.label)}
              {sortMark(column.id)}
            </BareButton>
            <Show when={columnWidths[column.id]}>
              {(width) => (
                <ColumnGrip
                  width={{ ...width(), reset: resetColumnWidths }}
                  name={t(column.label)}
                  fit={(grip) => widestCell(grip, index())}
                />
              )}
            </Show>
            <Show when={isLast(index()) && !onExportPage()}>
              <span class={styles.gear}>
                <ColumnsMenu control={hitLayout} names={columnNames} />
              </span>
            </Show>
          </span>
        )}
      </For>
    </div>
  );
}
