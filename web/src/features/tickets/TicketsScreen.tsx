import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { BareButton } from "../../shared/ui/Button";
import { ListFailure } from "../explorer/ListFailure";
import { ago, count } from "../projects/format";
import {
  TICKET_AUTHOR_SEPARATOR,
  TICKET_COLUMN,
  TICKET_COLUMNS,
  TICKET_HASH_SHOWN,
  TICKETS_SORT_KEY,
  TICKETS_TABLE_KEY,
} from "./consts";
import { ticketLink } from "./ticketLink";
import {
  chooseTicket,
  chosenTicket,
  createTicketCommits,
  createTicketList,
  type TicketCommit,
  type TicketList,
  type TicketRow,
} from "./tickets";
import styles from "./TicketsScreen.module.css";

const columns = createTableColumns(
  TICKETS_TABLE_KEY,
  TICKET_COLUMNS.map((column) => column.id),
);

/** The value a ticket has in a column, for the sort. */
function valueOf(row: TicketRow, column: string): string | number {
  return column === TICKET_COLUMN.commits
    ? row.commits
    : column === TICKET_COLUMN.last
      ? row.last
      : row.ticket;
}

/** One row: the number as the button that opens its commits, how many commits name it, and when. */
function TicketLine(props: { row: TicketRow }) {
  return (
    <tr class={chosenTicket() === props.row.ticket ? styles.chosen : undefined}>
      <td>
        <BareButton
          class={styles.pick}
          aria-pressed={chosenTicket() === props.row.ticket}
          onClick={() => chooseTicket(props.row.ticket)}
        >
          {props.row.ticket}
        </BareButton>
      </td>
      <td>{count(props.row.commits, currentLanguage())}</td>
      <td>{ago(props.row.last, Date.now(), currentLanguage())}</td>
    </tr>
  );
}

/** One commit of the chosen ticket. The subject is text of a foreign repository: shown as text. */
function CommitLine(props: { commit: TicketCommit }) {
  const who = () =>
    props.commit.author === null ? "" : `${props.commit.author}${TICKET_AUTHOR_SEPARATOR}`;
  return (
    <li class={styles.commit} title={props.commit.subject}>
      <span class={styles.hash}>{props.commit.commit.slice(0, TICKET_HASH_SHOWN)}</span>
      <span class={styles.subject}>{props.commit.subject}</span>
      <span class={styles.when}>
        {who()}
        {t(I18N_KEYS.TICKETS_FILES, { count: props.commit.files.length })}
        {TICKET_AUTHOR_SEPARATOR}
        {ago(props.commit.committed, Date.now(), currentLanguage())}
      </span>
    </li>
  );
}

/** The commits of the chosen ticket and, if the project has a link template, the link to the
 * tracker; the link is built here from the number and opens in a new tab. */
function Detail(props: { ticket: string; link: string }) {
  const commits = createTicketCommits();
  const href = () => ticketLink(props.link, props.ticket);
  return (
    <section
      class={styles.detail}
      aria-label={t(I18N_KEYS.TICKETS_COMMITS_TITLE, { ticket: props.ticket })}
    >
      <h2 class={styles.detailHead}>
        {t(I18N_KEYS.TICKETS_COMMITS_TITLE, { ticket: props.ticket })}
        <Show when={href()}>
          {(url) => (
            <a href={url()} target="_blank" rel="noopener noreferrer">
              {t(I18N_KEYS.TICKETS_OPEN_LINK, { ticket: props.ticket })}
            </a>
          )}
        </Show>
      </h2>
      <Show when={commits()}>
        {(read) => (
          <Show
            when={read().value}
            fallback={<ListFailure error={read().failure} general={I18N_KEYS.TICKETS_FAILED} />}
          >
            {(list) => (
              <Show
                when={list().length > 0}
                fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_COMMITS_NONE)}</p>}
              >
                <ul class={styles.list}>
                  <For each={list()}>{(commit) => <CommitLine commit={commit} />}</For>
                </ul>
              </Show>
            )}
          </Show>
        )}
      </Show>
    </section>
  );
}

/** The table of tickets, sortable, with handles for the widths of the columns. */
function TicketTable(props: { rows: readonly TicketRow[] }) {
  const sorting = createSorting(() => props.rows, valueOf, TICKETS_SORT_KEY);
  return (
    <div class={styles.wrap}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={TICKET_COLUMNS}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>{(row) => <TicketLine row={row} />}</For>
      </SortedTable>
    </div>
  );
}

/** The list of the tickets, or what to say instead of it, and the commits of the chosen one. */
function Found(props: { found: TicketList }) {
  return (
    <Show
      when={props.found.enabled}
      fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_OFF)}</p>}
    >
      <Show
        when={props.found.tickets.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_NONE)}</p>}
      >
        <TicketTable rows={props.found.tickets} />
      </Show>
      <Show when={chosenTicket()}>
        {(ticket) => <Detail ticket={ticket()} link={props.found.link} />}
      </Show>
      <p class={styles.note}>
        {t(props.found.link === "" ? I18N_KEYS.TICKETS_NOTE_NO_LINK : I18N_KEYS.TICKETS_NOTE_LINK)}
      </p>
    </Show>
  );
}

/** The tickets that commit messages name (mock 127): the list with how often and when, and the
 * commits of the ticket chosen. Nothing is asked of a tracker. */
export function TicketsScreen() {
  const list = createTicketList();
  return (
    <div class={styles.screen}>
      <h1>{t(I18N_KEYS.TICKETS_TITLE)}</h1>
      <p class={styles.sub}>{t(I18N_KEYS.TICKETS_SUBTITLE)}</p>
      <Show when={list()}>
        {(read) => (
          <Show
            when={read().value}
            fallback={<ListFailure error={read().failure} general={I18N_KEYS.TICKETS_FAILED} />}
          >
            {(found) => <Found found={found()} />}
          </Show>
        )}
      </Show>
    </div>
  );
}
