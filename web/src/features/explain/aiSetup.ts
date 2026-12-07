import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { AI_COMMAND, type AiProvider } from "./consts";

/** What the user chose for the AI explanation (`explain_ai.status`, ADR 0187). */
export interface AiChoice {
  enabled: boolean;
  provider: AiProvider;
  anthropic_model: string;
  local_endpoint: string;
  local_model: string;
  /** Seconds the server waits for the answer of the provider. */
  timeout_seconds: number;
  /** Most tokens the provider may write for one answer. */
  max_output_tokens: number;
}

/** How the AI explanation is set up. The API key never comes back, only whether one is stored. */
export interface AiStatus extends AiChoice {
  key_stored: boolean;
  /** Whether the view "AI explanation" can be used. */
  ready: boolean;
  /** Most characters of source text that are sent. */
  max_chars: number;
  /** Number of explanations kept so that an unchanged symbol is not sent again (ADR 0190). */
  cached_answers: number;
}

const [status, setStatus] = createSignal<AiStatus | null>(null);

/** The state as the last call got it; `null` before the first answer. */
export const aiStatus = status;

/** Asks the server how the AI explanation is set up. A failure keeps what is shown. */
export async function loadAiStatus(): Promise<void> {
  try {
    setStatus(await runCommand<AiStatus>(AI_COMMAND.status));
  } catch {
    // The settings and the view then treat the AI explanation as not set up.
  }
}

/** Saves the choices.
 *
 * @throws ApiError if the server refuses a value or cannot write it.
 */
export async function saveAiChoice(choice: AiChoice): Promise<void> {
  // The draft is the status of the server (it has more fields), and the command refuses a field
  // that is not a choice: only the seven choices go.
  const {
    enabled,
    provider,
    anthropic_model,
    local_endpoint,
    local_model,
    timeout_seconds,
    max_output_tokens,
  } = choice;
  setStatus(
    await runCommand<AiStatus>(AI_COMMAND.save, {
      enabled,
      provider,
      anthropic_model,
      local_endpoint,
      local_model,
      timeout_seconds,
      max_output_tokens,
    }),
  );
}

/** Stores the API key in the key store of the system; the page does not keep it.
 *
 * @throws ApiError if the key is refused or cannot be stored.
 */
export async function storeAiKey(key: string): Promise<void> {
  setStatus(await runCommand<AiStatus>(AI_COMMAND.keySet, { key }));
}

/** Removes the stored API key.
 *
 * @throws ApiError if the key store refuses.
 */
export async function removeAiKey(): Promise<void> {
  setStatus(await runCommand<AiStatus>(AI_COMMAND.keyDelete));
}

/** Forgets the kept explanations.
 *
 * @throws ApiError if the server refuses.
 */
export async function clearAiCache(): Promise<void> {
  setStatus(await runCommand<AiStatus>(AI_COMMAND.cacheClear));
}
