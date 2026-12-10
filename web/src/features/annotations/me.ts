import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";

const [name, setName] = createSignal<string | null>(null);

/** The name under which the person at this computer writes, as `auth.me` answered (issue 515);
 * "Mine" on the board is read from it. `null` until the server has answered. */
export const myName = name;

/** Asks the server who the user is. A failed call leaves the name as it was: "Mine" stays off. */
export async function loadMe(): Promise<void> {
  try {
    setName((await runCommand<{ name: string }>(COMMAND.me)).name);
  } catch {
    // The filter stays off; the board works without it.
  }
}

/** Forgets the name; for tests. */
export function forgetMe(): void {
  setName(null);
}
