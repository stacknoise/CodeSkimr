import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage } from "../../shared/i18n/i18n";
import { failed, type Failure } from "../explorer/failure";
import { AI_LEVEL, AI_POLL_MS, COMMAND, type AiLevel } from "./consts";

/** The answer of `symbols.explain_ai` (`AiExplainOut` in crates/app/src/ui_commands). */
export interface AiAnswer {
  symbol: number;
  name: string;
  language: string;
  provider: string;
  /** Number of lines and characters that are sent. */
  lines: number;
  chars: number;
  /** Hash of what would be sent; sending names it. */
  digest: string;
  sent: boolean;
  /** The explanation was kept from an earlier request; nothing was sent now. */
  cached: boolean;
  /** The text stops at the token limit of the model, not where the explanation ended. */
  cut_off: boolean;
  /** Since when a request for this very text runs (milliseconds since 1970), or `null`. */
  running_since_ms: number | null;
  /** What the AI has written so far, while the request runs: a part, never the answer. */
  partial_text: string | null;
  text: string | null;
  model: string | null;
}

const [answer, setAnswer] = createSignal<AiAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [level, setLevel] = createSignal<AiLevel>(AI_LEVEL.simple);
const [sentAt, setSentAt] = createSignal<number | null>(null);
const [livePart, setLivePart] = createSignal<string | null>(null);

/** Counts the calls started; the answer of an earlier one is dropped. */
let sequence = 0;
/** The timer of the next look at a request that runs. */
let poll: ReturnType<typeof setTimeout> | undefined;

/** What the server said last: what would be sent, or the explanation that came back. */
export const aiAnswer = answer;
/** Whether a call is running. */
export const aiBusy = busy;
/** Why the last call failed, `null` if it did not. */
export const aiFailure = failure;
/** How much the explanation says. */
export const aiLevel = level;
export const setAiLevel = setLevel;
/** Since when the AI works on the explanation of this text, in milliseconds since 1970: a request
 * of this page, or one that is still running from before (the page was left and opened again, or
 * another window sent it). `null` if none runs. */
export function aiWaitingSince(): number | null {
  const shown = answer();
  return sentAt() ?? (shown?.text == null ? (shown?.running_since_ms ?? null) : null);
}

/** The timer of the next look at the text so far of the request that this page sent. */
let live: ReturnType<typeof setTimeout> | undefined;

/** What the AI has written so far while it works on this text: from the request of this page or
 * from one that runs from before; `null` if it has written nothing yet. */
export function aiPartialText(): string | null {
  const shown = answer();
  return livePart() ?? (shown?.text == null ? (shown?.partial_text ?? null) : null);
}

/** Stops looking for the answer of a request that runs. */
export function stopAiPolling(): void {
  clearTimeout(poll);
  poll = undefined;
  stopLive();
}

function stopLive(): void {
  clearTimeout(live);
  live = undefined;
  setLivePart(null);
}

/** What is asked of the command. */
function callBody(
  project: number,
  symbol: number,
  how: { confirm: string | null; refresh: boolean },
) {
  return {
    project,
    symbol,
    level: level(),
    answer_language: currentLanguage(),
    send: how.confirm !== null,
    confirm: how.confirm,
    refresh: how.refresh,
  };
}

/** While this page's request is under way, looks every moment at the text that the AI has written
 * so far (the preview of the same request says it); sends nothing. */
function followLive(project: number, symbol: number, mine: number): void {
  live = setTimeout(async () => {
    try {
      const read = await runCommand<AiAnswer>(
        COMMAND.explainAi,
        callBody(project, symbol, { confirm: null, refresh: false }),
      );
      if (mine === sequence && live !== undefined) {
        setLivePart(read.partial_text);
      }
    } catch {
      // The call that sends reports a failure; a look that fails is just missed.
    }
    if (mine === sequence && live !== undefined) {
      followLive(project, symbol, mine);
    }
  }, AI_POLL_MS);
}

/** Looks again in a moment while a request for this text runs: the answer is shown as soon as
 * it is there (it is kept when the request ends). */
function watch(project: number, symbol: number, read: AiAnswer): void {
  stopAiPolling();
  if (read.running_since_ms !== null && read.text === null) {
    poll = setTimeout(
      () => void ask(project, symbol, { confirm: null, refresh: false }, true),
      AI_POLL_MS,
    );
  }
}

/** Runs one call of the command. Without `confirm` nothing leaves this computer: the answer says
 * what would be sent. With `refresh` a kept explanation is not used and the provider is asked. */
async function ask(
  project: number,
  symbol: number,
  how: { confirm: string | null; refresh: boolean },
  quiet = false,
): Promise<void> {
  stopAiPolling();
  sequence += 1;
  const mine = sequence;
  setBusy(!quiet);
  setFailure(null);
  setSentAt(how.confirm === null ? null : Date.now());
  if (how.confirm !== null) {
    followLive(project, symbol, mine);
  }
  try {
    const read = await runCommand<AiAnswer>(COMMAND.explainAi, callBody(project, symbol, how));
    if (mine === sequence) {
      setAnswer(read);
      watch(project, symbol, read);
    }
  } catch (error) {
    if (mine === sequence) {
      setFailure(failed(error));
    }
  } finally {
    if (mine === sequence) {
      setBusy(false);
      setSentAt(null);
      stopLive();
    }
  }
}

/** Shows what would be sent for a symbol; nothing is sent. */
export async function previewAi(project: number, symbol: number): Promise<void> {
  setAnswer(null);
  await ask(project, symbol, { confirm: null, refresh: false });
}

/** Sends the text that the preview named and shows the explanation. Only the digest of the preview
 * that the user saw is sent along, so the server sends no other text. A kept explanation of the same
 * text is shown without a request, unless `refresh` asks for a new one. */
export async function sendAi(project: number, symbol: number, refresh = false): Promise<void> {
  const shown = answer();
  if (shown === null || shown.symbol !== symbol) {
    return;
  }
  await ask(project, symbol, { confirm: shown.digest, refresh });
}
