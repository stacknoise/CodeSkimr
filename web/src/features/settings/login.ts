import { createSignal, onCleanup, onMount } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { keepCredential, refreshCredentials } from "../projects/credentials";
import {
  COUNTDOWN_PAD,
  MS_PER_SECOND,
  LOGIN_COMMAND,
  LOGIN_POLL_MS,
  LOGIN_PROVIDER,
  LOGIN_STATE,
  LOGIN_LINK_PREFIX,
  SECONDS_PER_MINUTE,
} from "./consts";

/** One sign-in as the server reports it. Nothing in it is a secret. */
export interface LoginRow {
  id: string;
  state: (typeof LOGIN_STATE)[keyof typeof LOGIN_STATE];
  user_code: string | null;
  verification_uri: string | null;
  remaining_secs: number | null;
  error: string | null;
}

/** What the form hands to the server. */
export interface LoginInput {
  id: string;
  provider: (typeof LOGIN_PROVIDER)[keyof typeof LOGIN_PROVIDER];
  client_id: string;
  host: string | null;
}

/** The rows and the time they were read, so that a countdown can run between two reads. */
const [read, setRead] = createSignal<{ rows: LoginRow[]; at: number }>({ rows: [], at: 0 });
/** The names whose stored credential the page already knows about. */
const reported = new Set<string>();

export const logins = (): LoginRow[] => read().rows;

/** Seconds left on the code of `row`, counted down from the time of the last read. */
export function secondsLeft(row: LoginRow, now: number): number {
  const spent = Math.floor((now - read().at) / MS_PER_SECOND);
  return Math.max(0, (row.remaining_secs ?? 0) - spent);
}

/** `m:ss` of a number of seconds. */
export function countdown(seconds: number): string {
  const rest = String(seconds % SECONDS_PER_MINUTE).padStart(COUNTDOWN_PAD, "0");
  return `${Math.floor(seconds / SECONDS_PER_MINUTE)}:${rest}`;
}

/** The page of a code as a link target, or `null` if it is not an HTTPS address. */
export function safeLink(uri: string | null): string | null {
  return uri !== null && uri.startsWith(LOGIN_LINK_PREFIX) ? uri : null;
}

/** A sign-in that stored its token adds its name to the credentials the page offers. */
function noteFinished(rows: LoginRow[]): void {
  for (const row of rows) {
    if (row.state === LOGIN_STATE.done && !reported.has(row.id)) {
      reported.add(row.id);
      keepCredential(row.id);
      void refreshCredentials();
    }
  }
}

/** Reads the sign-ins again. A failure keeps what is shown. */
export async function refreshLogins(): Promise<void> {
  try {
    const rows = await runCommand<LoginRow[]>(LOGIN_COMMAND.list);
    setRead({ rows, at: Date.now() });
    noteFinished(rows);
  } catch {
    // The next read tries again.
  }
}

/** Starts a sign-in and returns its first state, with the code. A new run of a name is reported
 * again when it ends.
 *
 * @throws ApiError with the registered code of the failure.
 */
export async function startLogin(input: LoginInput): Promise<LoginRow> {
  reported.delete(input.id);
  const row = await runCommand<LoginRow>(LOGIN_COMMAND.start, input);
  await refreshLogins();
  return row;
}

/** Stops a waiting sign-in, or forgets an ended one. */
export async function cancelLogin(id: string): Promise<void> {
  await runCommand(LOGIN_COMMAND.cancel, { id });
  await refreshLogins();
}

/** Reads the sign-ins when the screen opens and again every few seconds while one waits. */
export function useLoginPolling(): void {
  onMount(() => void refreshLogins());
  const timer = setInterval(() => {
    if (logins().some((row) => row.state === LOGIN_STATE.waiting)) {
      void refreshLogins();
    }
  }, LOGIN_POLL_MS);
  onCleanup(() => clearInterval(timer));
}
