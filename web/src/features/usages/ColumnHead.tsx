import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { ColumnGrip } from "../../shared/table/ColumnGrip";
import { SORT_MARK } from "../../shared/table/consts";
import { pressSort } from "../../shared/table/sort";
import { BareButton } from "../../shared/ui/Button";
import { columnWidths, gridColumns, resetColumnWidths } from "./columns";
import { HIT_COLUMNS } from "./consts";
import { widestCell } from "./fit";
import { hitSort, setHitSort } from "./usages";
import styles from "./HitList.module.css";

/** The mark of the sort in the head of a column, empty while another column sorts the list. */
function sortMark(id: string): string {
  const sort = hitSort();
  return sort?.column === id ? ` ${SORT_MARK[sort.direction]}` : "";
}

/** The labels of the columns of the hit list; a press sorts the list by the column, and every
 * column can be widened and narrowed. */
export function ColumnHead() {
  return (
    <div class={styles.columns} style={{ "grid-template-columns": gridColumns() }}>
      <For each={HIT_COLUMNS}>
        {(column, index) => (
          <span class={styles.cell}>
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
          </span>
        )}
      </For>
    </div>
  );
}
