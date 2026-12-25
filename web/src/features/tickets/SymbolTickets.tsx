import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { Facts } from "../../shared/ui/Facts";
import { ago } from "../projects/format";
import { GIT_AUTHOR_SEPARATOR } from "../explorer/consts";
import { CommitRow } from "../explorer/SymbolHistory";
import { createSymbolHistory, type SymbolCommit } from "../explorer/symbolCommits";
import { chooseTicket, type TicketSymbol } from "./tickets";
import { TICKET_LIST_SEPARATOR, TICKET_PANEL_COMMITS } from "./consts";
import styles from "./SymbolTickets.module.css";

/** The commits of a symbol that name a ticket, newest first. */
export function withTicket(commits: readonly SymbolCommit[]): SymbolCommit[] {
  return commits.filter((commit) => commit.tickets.length > 0);
}

/** The tickets those commits name, each once, the one named last first. */
export function ticketsOf(commits: readonly SymbolCommit[]): string[] {
  return [...new Set(commits.flatMap((commit) => commit.tickets))];
}

/** The tickets as buttons that choose the ticket in the list. */
function TicketButtons(props: { tickets: readonly string[] }) {
  return (
    <span class={styles.tickets}>
      <For each={props.tickets}>
        {(ticket) => (
          <BareButton class={styles.ticket} onClick={() => chooseTicket(ticket)}>
            {ticket}
          </BareButton>
        )}
      </For>
    </span>
  );
}

/** The facts and the commits of a symbol whose newest commit with a ticket is `latest`. */
function Found(props: { commits: SymbolCommit[]; latest: SymbolCommit }) {
  const lastText = () =>
    `${props.latest.tickets.join(TICKET_LIST_SEPARATOR)}${GIT_AUTHOR_SEPARATOR}${ago(props.latest.committed, Date.now(), currentLanguage())}`;
  return (
    <>
      <Facts
        items={[
          {
            label: t(I18N_KEYS.TICKETS_PANEL_TICKETS),
            value: <TicketButtons tickets={ticketsOf(props.commits)} />,
          },
          { label: t(I18N_KEYS.TICKETS_PANEL_LAST), value: lastText() },
        ]}
      />
      <h4 class={styles.sub}>{t(I18N_KEYS.TICKETS_PANEL_COMMITS)}</h4>
      <ul class={styles.list}>
        <For each={props.commits.slice(0, TICKET_PANEL_COMMITS)}>
          {(commit) => <CommitRow commit={commit} />}
        </For>
      </ul>
    </>
  );
}

/** The tickets and the commits with a ticket of the chosen symbol (mock 127, the way back from a
 * symbol to its tickets). Read with `git_history.file` for the lines of the symbol, so it is the
 * same approximation as the list of symbols. */
export function SymbolTickets(props: { project: number; symbol: TicketSymbol }) {
  const history = createSymbolHistory(() => ({
    project: props.project,
    path: props.symbol.path,
    firstLine: props.symbol.firstLine,
    lastLine: props.symbol.lastLine,
  }));
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.TICKETS_PANEL_TITLE)}>
      <h3 class={styles.head}>{t(I18N_KEYS.TICKETS_PANEL_TITLE)}</h3>
      <p class={styles.name}>{props.symbol.name}</p>
      <Show when={history()}>
        {(found) => (
          <Show
            when={withTicket(found().commits)[0]}
            fallback={<p class={styles.note}>{t(I18N_KEYS.TICKETS_PANEL_NONE)}</p>}
          >
            {(latest) => <Found commits={withTicket(found().commits)} latest={latest()} />}
          </Show>
        )}
      </Show>
    </section>
  );
}
