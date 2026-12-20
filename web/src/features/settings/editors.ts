import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import {
  CODE_GROUP,
  CODE_JOINER,
  DIGIT_PAD,
  COUNTDOWN_PAD,
  EDITORS_LIST_COMMAND,
  EDITORS_PAIRING_COMMAND,
  EDITORS_REVOKE_COMMAND,
  MS_PER_SECOND,
  SECONDS_PER_MINUTE,
} from "./consts";

/** One connected editor, as `editors.list` answers it. Times are seconds since 1970. */
export interface EditorRow {
  id: number;
  name: string;
  kind: string;
  host: string;
  created: number;
  last_used: number | null;
}

/** What `editors.list` and `editors.revoke` answer. */
interface EditorsAnswer {
  schema: number;
  editors: EditorRow[];
}

/** What `editors.pairing_start` answers. */
export interface Pairing {
  schema: number;
  code: string;
  expires_in_seconds: number;
}

const [list, setList] = createSignal<EditorRow[] | null>(null);

/** The connected editors as the last call got them; `null` before the first answer. */
export const editors = list;

/** Reads the list of the connected editors.
 *
 * @throws ApiError if the server cannot be asked.
 */
export async function loadEditors(): Promise<void> {
  setList((await runCommand<EditorsAnswer>(EDITORS_LIST_COMMAND)).editors);
}

/** Makes a new pairing code; it voids the one before.
 *
 * @throws ApiError `EDT-201` during the pause after wrong tries, `EDT-501` at 16 editors.
 */
export function startPairing(): Promise<Pairing> {
  return runCommand<Pairing>(EDITORS_PAIRING_COMMAND);
}

/** Takes the key of one editor back; the list is the one the server answers with.
 *
 * @throws ApiError `EDT-202` if the editor is gone already.
 */
export async function revokeEditor(id: number): Promise<void> {
  setList((await runCommand<EditorsAnswer>(EDITORS_REVOKE_COMMAND, { id })).editors);
}

/** The code in two groups for reading, "K7Q2-M29X". */
export function groupedCode(code: string): string {
  return code.length <= CODE_GROUP
    ? code
    : [code.slice(0, CODE_GROUP), code.slice(CODE_GROUP)].join(CODE_JOINER);
}

/** The time that is left as minutes and seconds, "1:42"; below zero it is "0:00". */
export function countdownText(secondsLeft: number): string {
  const whole = Math.max(0, Math.ceil(secondsLeft));
  const seconds = String(whole % SECONDS_PER_MINUTE).padStart(COUNTDOWN_PAD, DIGIT_PAD);
  return `${Math.floor(whole / SECONDS_PER_MINUTE)}:${seconds}`;
}

/** The seconds from `now` to `deadline` (both milliseconds). */
export function secondsUntil(deadline: number, now: number): number {
  return Math.max(0, (deadline - now) / MS_PER_SECOND);
}
