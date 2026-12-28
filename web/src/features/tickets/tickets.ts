import { createEffect, createResource, createSignal, on } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { failed, type Failure } from "../explorer/failure";
import { TICKET_COMMAND, TICKET_READ_LIMIT } from "./consts";

/** One ticket number that commit messages name. */
export interface TicketRow {
  ticket: string;
  commits: number;
  /** When the newest commit with it was made, in seconds since 1970. */
  last: number;
  /** How many different files those commits changed. */
  files: number;
  /** How many symbols of the newest scan their changed lines touch; `null` for a ticket beyond the
   * first ones of the list (the server counts only those) or without a scan. */
  symbols: number | null;
  /** How many different people wrote them; only the number. `null` if the project shows no
   * author. */
  authors: number | null;
  /** The subject of the oldest commit with it, text of a foreign repository. */
  title: string;
}

/** One file a commit changed. */
export interface TicketChange {
  path: string;
  added: number;
  removed: number;
}

/** One commit that names a ticket. The subject is text of a foreign repository: it is shown as
 * text and nothing is done because of it. */
export interface TicketCommit {
  commit: string;
  committed: number;
  subject: string;
  /** Who wrote it as far as the project shows authors; `null` if it shows none. */
  author: string | null;
  files: TicketChange[];
}

/** What the screen shows of the tickets of the project. */
export interface TicketList {
  enabled: boolean;
  /** The link template of the project, empty if there is none. */
  link: string;
  tickets: TicketRow[];
  /** How many commits name no ticket at all; 0 while a pattern is chosen. */
  withoutTicket: number;
  /** The patterns the list can be narrowed to, in the order of their positions. */
  patterns: string[];
}

/** The position of the pattern the user chose in the list, `null` for all tickets. Kept apart
 * from the list so that a new reading of the list does not lose it. */
const [chosenPatternState, setChosenPattern] = createSignal<number | null>(null);
export const chosenPattern = chosenPatternState;
export const choosePattern = setChosenPattern;

/** What was read for one thing, or why it could not be; `key` says which thing, so that what
 * was read for another one is never shown. */
export type Read<Value> =
  { key: string; value: Value; failure: null } | { key: string; value: null; failure: Failure };

async function attempt<Value>(key: string, call: () => Promise<Value>): Promise<Read<Value>> {
  try {
    return { key, value: await call(), failure: null };
  } catch (error) {
    return { key, value: null, failure: failed(error) };
  }
}

/** The tickets of the open project, and its link template, read again for another project. */
export function createTicketList() {
  choosePattern(null);
  createEffect(on(activeProject, () => choosePattern(null), { defer: true }));
  const [read] = createResource(
    () => {
      const project = activeProject();
      return project === null ? null : { project, pattern: chosenPattern() };
    },
    (asked) =>
      attempt(String(asked.project), async (): Promise<TicketList> => {
        const [settings, list] = await Promise.all([
          runCommand<{ ticket_link?: string }>(TICKET_COMMAND.settings, { project: asked.project }),
          runCommand<{
            enabled: boolean;
            tickets: TicketRow[];
            without_ticket: number;
            patterns: string[];
          }>(TICKET_COMMAND.tickets, {
            project: asked.project,
            limit: TICKET_READ_LIMIT,
            ...(asked.pattern === null ? {} : { pattern: asked.pattern }),
          }),
        ]);
        return {
          enabled: list.enabled,
          tickets: list.tickets,
          withoutTicket: list.without_ticket,
          patterns: list.patterns,
          link: settings.ticket_link ?? "",
        };
      }),
  );
  return (): Read<TicketList> | undefined => {
    const found = read.latest;
    return found?.key === String(activeProject()) ? found : undefined;
  };
}

const keyOf = (project: number, ticket: string): string => JSON.stringify([project, ticket]);

/** The ticket the user chose in the list; kept apart from the list so that a new reading of the
 * list does not lose it. */
const [chosen, choose] = createSignal<string | null>(null);
export const chosenTicket = chosen;
export const chooseTicket = choose;

/** What is read for the chosen ticket with `call`, read again for another ticket. `undefined`
 * while it is read or while no ticket is chosen. */
function createForChosen<Value>(
  call: (asked: { project: number; ticket: string }) => Promise<Value>,
) {
  const [read] = createResource(
    () => {
      const project = activeProject();
      const ticket = chosen();
      return project === null || ticket === null ? null : { project, ticket };
    },
    (asked) => attempt(keyOf(asked.project, asked.ticket), () => call(asked)),
  );
  return (): Read<Value> | undefined => {
    const found = read.latest;
    const project = activeProject();
    const ticket = chosen();
    return project !== null && ticket !== null && found?.key === keyOf(project, ticket)
      ? found
      : undefined;
  };
}

/** The commits that name the chosen ticket. */
export function createTicketCommits() {
  return createForChosen(async (asked) => {
    const answer = await runCommand<{ commits: TicketCommit[] }>(TICKET_COMMAND.ticket, {
      ...asked,
      limit: TICKET_READ_LIMIT,
    });
    return answer.commits;
  });
}

/** A symbol of the newest scan whose lines commits of the ticket changed. */
export interface TicketSymbol {
  path: string;
  name: string;
  kind: string;
  firstLine: number;
  lastLine: number;
  /** How many commits of the ticket touched its lines. */
  commits: number;
}

/** The symbols of the chosen ticket: what to show, or why there is nothing. */
export interface TicketSymbols {
  /** Whether the project has a scan to take symbols from. */
  scanned: boolean;
  symbols: TicketSymbol[];
  /** Whether more files or symbols exist than were answered. */
  more: boolean;
}

/** The symbols whose lines the commits of the chosen ticket changed (an approximation over lines). */
export function createTicketSymbols() {
  return createForChosen(async (asked): Promise<TicketSymbols> => {
    const answer = await runCommand<{
      scanned: boolean;
      more: boolean;
      symbols: {
        path: string;
        name: string;
        kind: string;
        first_line: number;
        last_line: number;
        commits: number;
      }[];
    }>(TICKET_COMMAND.symbols, asked);
    return {
      scanned: answer.scanned,
      more: answer.more,
      symbols: answer.symbols.map((symbol) => ({
        path: symbol.path,
        name: symbol.name,
        kind: symbol.kind,
        firstLine: symbol.first_line,
        lastLine: symbol.last_line,
        commits: symbol.commits,
      })),
    };
  });
}
