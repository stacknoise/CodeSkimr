import { For, Match, Show, Switch } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { ago } from "../projects/format";
import { COMMIT_SHOWN, HISTORY_COLUMNS, HISTORY_TABLE_KEY, SORT_KEY, TASK } from "./consts";
import { workHistory, type StateRow } from "./history";
import { openWork } from "./page";
import styles from "./WorkScreen.module.css";

const columns = createTableColumns(
  HISTORY_TABLE_KEY,
  HISTORY_COLUMNS.map((column) => column.id),
  true,
);

/** The states in a sorted table; the fork state carries a pill. */
function States(props: { rows: StateRow[] }) {
  const sorting = createSorting(
    () => props.rows,
    (row, column) => String(row[column as keyof StateRow] ?? ""),
    SORT_KEY,
  );
  return (
    <div class={styles.card}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={HISTORY_COLUMNS}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>
          {(row) => (
            <tr>
              <td>{ago(row.scanned, Date.now(), currentLanguage())}</td>
              <td class={styles.branch} title={row.commit ?? ""}>
                {(row.commit ?? "").slice(0, COMMIT_SHOWN)}
                <Show when={row.fork}>
                  <Pill>{t(I18N_KEYS.WORK_HISTORY_FORK)}</Pill>
                </Show>
              </td>
              <td>{row.symbols}</td>
              <td>{row.files}</td>
            </tr>
          )}
        </For>
      </SortedTable>
    </div>
  );
}

/** The tab "History": the states of the work that were scanned, the newest first. */
export function HistoryTab() {
  const current = () => workHistory().work === openWork();
  return (
    <Switch>
      <Match when={current() && workHistory().status === TASK.failed}>
        <LoadFailure
          failure={{ code: workHistory().code }}
          fallback={I18N_KEYS.WORK_HISTORY_FAILED}
        />
      </Match>
      <Match when={current() && workHistory().status === TASK.ready}>
        <Show
          when={workHistory().states.length > 0}
          fallback={<p class={styles.empty}>{t(I18N_KEYS.WORK_HISTORY_NONE)}</p>}
        >
          <States rows={workHistory().states} />
        </Show>
      </Match>
      <Match when={true}>
        <p class={styles.empty}>{t(I18N_KEYS.WORK_PAGE_LOADING)}</p>
      </Match>
    </Switch>
  );
}
