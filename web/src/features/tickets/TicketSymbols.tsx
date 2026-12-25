import { createEffect, createSignal, For, on, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { BareButton } from "../../shared/ui/Button";
import { ListFailure } from "../explorer/ListFailure";
import { createTicketSymbols, type TicketSymbol, type TicketSymbols } from "./tickets";
import { SymbolTickets } from "./SymbolTickets";
import styles from "./TicketSymbols.module.css";

/** The lines of a symbol as `path:first-last`; the path is text of a foreign repository. */
function placeOf(symbol: TicketSymbol): string {
  return `${symbol.path}:${symbol.firstLine}-${symbol.lastLine}`;
}

/** One symbol: its name and kind, where it is, and how many commits of the ticket touched it. */
function SymbolLine(props: {
  symbol: TicketSymbol;
  chosen: boolean;
  onChoose: (symbol: TicketSymbol) => void;
}) {
  return (
    <li class={styles.symbol} title={placeOf(props.symbol)}>
      <BareButton
        class={styles.name}
        aria-pressed={props.chosen}
        onClick={() => props.onChoose(props.symbol)}
      >
        {props.symbol.name}
      </BareButton>
      <span class={styles.kind}>{props.symbol.kind}</span>
      <span class={styles.place}>{placeOf(props.symbol)}</span>
      <span class={styles.commits}>
        {t(I18N_KEYS.TICKETS_SYMBOL_COMMITS, { count: props.symbol.commits })}
      </span>
    </li>
  );
}

/** The list, or what to say instead of it, with the note that the match is an approximation. */
function Listing(props: {
  found: TicketSymbols;
  chosen: TicketSymbol | null;
  onChoose: (symbol: TicketSymbol) => void;
}) {
  const empty = () =>
    props.found.scanned ? I18N_KEYS.TICKETS_SYMBOLS_NONE : I18N_KEYS.TICKETS_SYMBOLS_NOT_SCANNED;
  return (
    <>
      <Show
        when={props.found.symbols.length > 0}
        fallback={<p class={styles.note}>{t(empty())}</p>}
      >
        <ul class={styles.list}>
          <For each={props.found.symbols}>
            {(symbol) => (
              <SymbolLine
                symbol={symbol}
                chosen={props.chosen === symbol}
                onChoose={props.onChoose}
              />
            )}
          </For>
        </ul>
      </Show>
      <Show when={props.found.more}>
        <p class={styles.note}>{t(I18N_KEYS.TICKETS_SYMBOLS_MORE)}</p>
      </Show>
      <p class={styles.note}>{t(I18N_KEYS.TICKETS_SYMBOLS_NOTE)}</p>
    </>
  );
}

/** The symbols of the newest scan whose lines the commits of the chosen ticket changed (mock 127). */
export function TicketSymbolsSection(props: { ticket: string }) {
  const read = createTicketSymbols();
  const [chosen, choose] = createSignal<TicketSymbol | null>(null);
  createEffect(
    on(
      () => props.ticket,
      () => choose(null),
      { defer: true },
    ),
  );
  return (
    <div class={styles.row}>
      <section
        class={styles.section}
        aria-label={t(I18N_KEYS.TICKETS_SYMBOLS_TITLE, { ticket: props.ticket })}
      >
        <h2 class={styles.head}>{t(I18N_KEYS.TICKETS_SYMBOLS_TITLE, { ticket: props.ticket })}</h2>
        <Show when={read()}>
          {(found) => (
            <Show
              when={found().value}
              fallback={<ListFailure error={found().failure} general={I18N_KEYS.TICKETS_FAILED} />}
            >
              {(symbols) => <Listing found={symbols()} chosen={chosen()} onChoose={choose} />}
            </Show>
          )}
        </Show>
      </section>
      <Show when={chosen()}>
        {(symbol) => (
          <Show when={activeProject()}>
            {(project) => <SymbolTickets project={project()} symbol={symbol()} />}
          </Show>
        )}
      </Show>
    </div>
  );
}
