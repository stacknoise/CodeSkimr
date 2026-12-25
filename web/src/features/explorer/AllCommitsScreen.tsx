import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { ago } from "../projects/format";
import { chosenSymbol, type ChosenSymbol } from "./allCommits";
import {
  COMMITS_COLUMN,
  COMMITS_SORT_KEY,
  COMMITS_TABLE_KEY,
  COMMITS_TICKET_SEPARATOR,
  GIT_HASH_SHOWN,
} from "./consts";
import { createSymbolHistory, type SymbolCommit } from "./symbolCommits";
import styles from "./AllCommitsScreen.module.css";

const HEADS = [
  { id: COMMITS_COLUMN.commit, label: I18N_KEYS.EXPLORER_COMMITS_COL_COMMIT },
  { id: COMMITS_COLUMN.when, label: I18N_KEYS.EXPLORER_COMMITS_COL_WHEN },
  { id: COMMITS_COLUMN.author, label: I18N_KEYS.EXPLORER_COMMITS_COL_AUTHOR },
  { id: COMMITS_COLUMN.subject, label: I18N_KEYS.EXPLORER_COMMITS_COL_SUBJECT },
  { id: COMMITS_COLUMN.tickets, label: I18N_KEYS.EXPLORER_COMMITS_COL_TICKETS },
] as const;

const columns = createTableColumns(
  COMMITS_TABLE_KEY,
  HEADS.map((head) => head.id),
);

/** The value a commit has in a column, for the sort. */
function valueOf(commit: SymbolCommit, column: string): string | number {
  const values: Record<string, string | number> = {
    [COMMITS_COLUMN.commit]: commit.commit,
    [COMMITS_COLUMN.when]: commit.committed,
    [COMMITS_COLUMN.author]: commit.author ?? "",
    [COMMITS_COLUMN.subject]: commit.subject,
    [COMMITS_COLUMN.tickets]: commit.tickets.join(COMMITS_TICKET_SEPARATOR),
  };
  return values[column] ?? "";
}

/** One commit. The subject is text of a foreign repository: it is shown as text only. */
function Line(props: { commit: SymbolCommit }) {
  return (
    <tr>
      <td class={styles.hash}>{props.commit.commit.slice(0, GIT_HASH_SHOWN)}</td>
      <td>{ago(props.commit.committed, Date.now(), currentLanguage())}</td>
      <td>{props.commit.author}</td>
      <td class={styles.subject} title={props.commit.subject}>
        {props.commit.subject}
      </td>
      <td>{props.commit.tickets.join(COMMITS_TICKET_SEPARATOR)}</td>
    </tr>
  );
}

/** The sortable table of the commits. */
function Table(props: { commits: readonly SymbolCommit[] }) {
  const sorting = createSorting(() => props.commits, valueOf, COMMITS_SORT_KEY);
  return (
    <div class={styles.wrap}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={HEADS}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>{(commit) => <Line commit={commit} />}</For>
      </SortedTable>
    </div>
  );
}

/** The commits of the symbol, or what to say instead of them. */
function Listing(props: { symbol: ChosenSymbol }) {
  const history = createSymbolHistory(() => props.symbol.place);
  return (
    <Show when={history() !== undefined}>
      <Show
        when={history()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.EXPLORER_COMMITS_FAILED)}</p>}
      >
        {(found) => (
          <Show
            when={found().commits.length > 0}
            fallback={<p class={styles.note}>{t(I18N_KEYS.EXPLORER_COMMITS_NONE)}</p>}
          >
            <Table commits={found().commits} />
            <Show when={found().more}>
              <p class={styles.note}>{t(I18N_KEYS.EXPLORER_COMMITS_MORE)}</p>
            </Show>
            <p class={styles.note}>{t(I18N_KEYS.EXPLORER_GIT_APPROXIMATE)}</p>
          </Show>
        )}
      </Show>
    </Show>
  );
}

/** All commits that changed the lines of one symbol (mock 122, the button "All commits" of the
 * explorer panel). It reads the same answer as the panel, up to the most the command gives. */
export function AllCommitsScreen() {
  return (
    <div class={styles.screen}>
      <h1>{t(I18N_KEYS.EXPLORER_COMMITS_TITLE)}</h1>
      <Show
        when={chosenSymbol()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.EXPLORER_COMMITS_NONE_CHOSEN)}</p>}
      >
        {(symbol) => (
          <>
            <p class={styles.sub}>
              {t(I18N_KEYS.EXPLORER_COMMITS_SUBTITLE, {
                name: symbol().name,
                place: `${symbol().place.path}:${symbol().place.firstLine}-${symbol().place.lastLine}`,
              })}
            </p>
            <Listing symbol={symbol()} />
          </>
        )}
      </Show>
    </div>
  );
}
