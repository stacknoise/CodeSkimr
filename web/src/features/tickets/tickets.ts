import { createResource, createSignal } from "solid-js";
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
  /** How many commits name no ticket at all. */
  withoutTicket: number;
}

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
  const [read] = createResource(activeProject, (project) =>
    attempt(String(project), async (): Promise<TicketList> => {
      const [settings, list] = await Promise.all([
        runCommand<{ ticket_link?: string }>(TICKET_COMMAND.settings, { project }),
        runCommand<{ enabled: boolean; tickets: TicketRow[]; without_ticket: number }>(
          TICKET_COMMAND.tickets,
          {
            project,
            limit: TICKET_READ_LIMIT,
          },
        ),
      ]);
      return {
        enabled: list.enabled,
        tickets: list.tickets,
        withoutTicket: list.without_ticket,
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

/** The commits that name the chosen ticket, read again for another ticket. `undefined` while
 * they are read or while no ticket is chosen. */
export function createTicketCommits() {
  const [read] = createResource(
    () => {
      const project = activeProject();
      const ticket = chosen();
      return project === null || ticket === null ? null : { project, ticket };
    },
    (asked) =>
      attempt(keyOf(asked.project, asked.ticket), async () => {
        const answer = await runCommand<{ commits: TicketCommit[] }>(TICKET_COMMAND.ticket, {
          ...asked,
          limit: TICKET_READ_LIMIT,
        });
        return answer.commits;
      }),
  );
  return (): Read<TicketCommit[]> | undefined => {
    const found = read.latest;
    const project = activeProject();
    const ticket = chosen();
    return project !== null && ticket !== null && found?.key === keyOf(project, ticket)
      ? found
      : undefined;
  };
}
