import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { BareButton } from "../../shared/ui/Button";
import { ChoiceSelect, type ChoiceOption } from "../../shared/ui/ChoiceSelect";
import { TextInput } from "../../shared/ui/TextInput";
import { ListFailure } from "../explorer/ListFailure";
import { MS_PER_SECOND } from "../projects/consts";
import { ago, count } from "../projects/format";
import {
  TICKET_AUTHOR_SEPARATOR,
  TICKET_COLUMN,
  TICKET_COLUMNS,
  TICKET_SYMBOLS_UNKNOWN_SORT,
  TICKET_HASH_SHOWN,
  TICKET_MONTH_SECONDS,
  TICKET_NO_VALUE,
  TICKET_PATTERN_ALL,
  TICKET_PERIOD_ALL,
  TICKET_PERIODS,
  TICKETS_SORT_KEY,
  TICKETS_TABLE_KEY,
} from "./consts";
import { ticketLink } from "./ticketLink";
import { TicketSymbolsSection } from "./TicketSymbols";
import {
  chooseTicket,
  chosenPattern,
  choosePattern,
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
  const numbers: Record<string, number> = {
    [TICKET_COLUMN.commits]: row.commits,
    [TICKET_COLUMN.files]: row.files,
    [TICKET_COLUMN.symbols]: row.symbols ?? TICKET_SYMBOLS_UNKNOWN_SORT,
    [TICKET_COLUMN.last]: row.last,
    [TICKET_COLUMN.authors]: row.authors ?? 0,
  };
  return numbers[column] ?? row.ticket;
}

/** One row: the number as the button that opens its commits, what the oldest commit called it, and
 * how many commits, files and people it has and when it was last named. The title is text of a
 * foreign repository: shown as text. */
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
        <span class={styles.title} title={props.row.title}>
          {props.row.title}
        </span>
      </td>
      <td>{count(props.row.commits, currentLanguage())}</td>
      <td>{count(props.row.files, currentLanguage())}</td>
      <td>
        {props.row.symbols === null ? TICKET_NO_VALUE : count(props.row.symbols, currentLanguage())}
      </td>
      <td>{ago(props.row.last, Date.now(), currentLanguage())}</td>
      <td>
        {props.row.authors === null
          ? TICKET_NO_VALUE
          : t(I18N_KEYS.TICKETS_AUTHORS, { count: props.row.authors })}
      </td>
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

/** The last row: the commits that name no ticket, only counted. */
function WithoutTicket(props: { commits: number }) {
  return (
    <tr class={styles.without}>
      <td>{t(I18N_KEYS.TICKETS_WITHOUT)}</td>
      <td>{count(props.commits, currentLanguage())}</td>
      <td>{TICKET_NO_VALUE}</td>
      <td>{TICKET_NO_VALUE}</td>
      <td>{TICKET_NO_VALUE}</td>
    </tr>
  );
}

/** The table of tickets, sortable, with handles for the widths of the columns. */
function TicketTable(props: { rows: readonly TicketRow[]; without: number }) {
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
        <Show when={props.without > 0}>
          <WithoutTicket commits={props.without} />
        </Show>
      </SortedTable>
    </div>
  );
}

/** The field that narrows the list to the tickets whose number holds the text. */
function Search(props: { query: string; onQuery: (query: string) => void }) {
  return (
    <TextInput
      type="search"
      value={props.query}
      placeholder={t(I18N_KEYS.TICKETS_SEARCH_PLACEHOLDER)}
      aria-label={t(I18N_KEYS.TICKETS_SEARCH_LABEL)}
      onInput={(event) => props.onQuery(event.currentTarget.value)}
    />
  );
}

/** The card that says what the program does with the number: it reads it and asks nobody. */
function Note(props: { link: string }) {
  return (
    <section class={styles.card}>
      <h2 class={styles.cardTitle}>{t(I18N_KEYS.TICKETS_NOTE_TITLE)}</h2>
      <p class={styles.cardText}>
        {t(props.link === "" ? I18N_KEYS.TICKETS_NOTE_NO_LINK : I18N_KEYS.TICKETS_NOTE_LINK)}
      </p>
    </section>
  );
}

/** The tickets whose number holds the text of the search, without regard to case, and whose newest
 * commit is not older than `months` months (`null`: any age). */
function narrowed(rows: readonly TicketRow[], query: string, months: number | null): TicketRow[] {
  const wanted = query.trim().toLowerCase();
  const oldest =
    months === null ? -Infinity : Date.now() / MS_PER_SECOND - months * TICKET_MONTH_SECONDS;
  return rows.filter((row) => row.ticket.toLowerCase().includes(wanted) && row.last >= oldest);
}

/** The choices of the period, "all" first and then from short to long. */
function periodOptions(): ChoiceOption<string>[] {
  return TICKET_PERIODS.map((months) =>
    months === null
      ? { id: TICKET_PERIOD_ALL, text: t(I18N_KEYS.TICKETS_PERIOD_ALL) }
      : { id: String(months), text: t(I18N_KEYS.TICKETS_PERIOD_MONTHS, { count: months }) },
  );
}

/** The choices of the pattern: "all" first, then the patterns in the order of their positions. */
function patternOptions(patterns: readonly string[]): ChoiceOption<string>[] {
  return [
    { id: TICKET_PATTERN_ALL, text: t(I18N_KEYS.TICKETS_PATTERN_ALL) },
    ...patterns.map((text, position) => ({ id: String(position), text })),
  ];
}

/** The search, the list of the tickets and the commits of the chosen one. */
function Listed(props: { found: TicketList }) {
  const [query, setQuery] = createSignal("");
  const [period, setPeriod] = createSignal(TICKET_PERIOD_ALL);
  const rows = createMemo(() =>
    narrowed(
      props.found.tickets,
      query(),
      period() === TICKET_PERIOD_ALL ? null : Number(period()),
    ),
  );
  return (
    <>
      <div class={styles.filters}>
        <Search query={query()} onQuery={setQuery} />
        <ChoiceSelect
          ordered
          label={t(I18N_KEYS.TICKETS_PERIOD_LABEL)}
          options={periodOptions()}
          value={period()}
          onChange={setPeriod}
        />
        <Show when={props.found.patterns.length > 0}>
          <ChoiceSelect
            ordered
            label={t(I18N_KEYS.TICKETS_PATTERN_LABEL)}
            options={patternOptions(props.found.patterns)}
            value={chosenPattern() === null ? TICKET_PATTERN_ALL : String(chosenPattern())}
            onChange={(id) => choosePattern(id === TICKET_PATTERN_ALL ? null : Number(id))}
          />
        </Show>
      </div>
      <Show
        when={rows().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_SEARCH_NONE)}</p>}
      >
        <TicketTable rows={rows()} without={props.found.withoutTicket} />
      </Show>
    </>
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
        when={props.found.tickets.length > 0 || chosenPattern() !== null}
        fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_NONE)}</p>}
      >
        <Listed found={props.found} />
      </Show>
      <Show when={chosenTicket()}>
        {(ticket) => (
          <>
            <Detail ticket={ticket()} link={props.found.link} />
            <TicketSymbolsSection ticket={ticket()} />
          </>
        )}
      </Show>
      <Note link={props.found.link} />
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
