import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { AUTOSTART_SET_COMMAND, AUTOSTART_STATUS_COMMAND } from "./consts";

/** What `autostart.status` and `autostart.set` answer (ADR 0271). */
export interface AutostartStatus {
  /** Whether this system can start the program at login (Windows and macOS). */
  supported: boolean;
  /** Whether the entry in the start list of the system exists now. */
  enabled: boolean;
}

const [state, setState] = createSignal<AutostartStatus | null>(null);

/** The start with the login as the last call got it; `null` before the first answer. */
export const autostartStatus = state;

/** Asks the system whether the program starts with the login.
 *
 * @throws ApiError if the server cannot be asked.
 */
export async function loadAutostart(): Promise<void> {
  // An answer from an earlier visit must not be shown as if it were the system's word now.
  setState(null);
  setState(await runCommand<AutostartStatus>(AUTOSTART_STATUS_COMMAND));
}

/** Switches the start with the login on or off; the answer is what the system says afterwards.
 *
 * @throws ApiError (`APP-608`) if the entry cannot be written.
 */
export async function chooseAutostart(enabled: boolean): Promise<void> {
  setState(await runCommand<AutostartStatus>(AUTOSTART_SET_COMMAND, { enabled }));
}
