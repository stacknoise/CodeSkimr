import { createSignal } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { matchesAll, searchTerms } from "../../shared/ui/textMatch";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import {
  EDIT,
  EFFECTIVE_COMMAND,
  GROUP_TEXTS,
  KEY_SEPARATOR,
  LIST_SEPARATOR,
  NO_VALUE,
  PARAMETER_TEXTS,
  ORIGIN,
  SET_VALUE_COMMAND,
  UNIT_SUFFIXES,
} from "./consts";

/** One setting as `settings.effective` answers it. */
export interface EffectiveSetting {
  /** The dotted key path. */
  key: string;
  /** The value as TOML text; empty if it is secret. */
  value: string;
  origin: (typeof ORIGIN)[keyof typeof ORIGIN];
  hidden: boolean;
  /** The value of the shipped default, as TOML text. */
  default: string;
  /** Whether the value can be changed here and from when it would count. */
  edit: (typeof EDIT)[keyof typeof EDIT];
  /** A saved value that counts from the next start; `null` if there is none. */
  pending: string | null;
}

/** The answer of `settings.effective`. */
export interface EffectiveSettings {
  user_file: { path: string; found: boolean } | null;
  overrides: string[];
  settings: EffectiveSetting[];
  /** The installed memory of the computer in MB; `null` if the system cannot say. */
  installed_memory_mb: number | null;
}

/** A table of the configuration with its settings. */
export interface SettingGroup {
  name: string;
  settings: EffectiveSetting[];
}

const [loaded, setLoaded] = createSignal<EffectiveSettings | null>(null);
const [failed, setFailed] = createSignal(false);
const [failureCode, setFailureCode] = createSignal<ErrorCode | null>(null);
const [search, setSearch] = createSignal("");

/** The text the list of effective settings is narrowed to; it comes from the tab bar. */
export const effectiveSearch = search;
/** Narrows the list of effective settings. */
export const setEffectiveSearch = setSearch;

/** The settings as the last call got them; `null` before the first answer. */
export const effectiveSettings = loaded;
/** Whether the last call got no answer. */
export const effectiveFailed = failed;
/** The registered code of the failure, if it had one. */
export const effectiveFailureCode = failureCode;

/** The number of the newest read that was started; an older answer that arrives later is dropped. */
let newestRead = 0;

/** Asks the server for the settings in effect. A failure keeps what the screen shows. Reads can
 * overlap (every panel reads when it opens, a save reads again): only the answer of the newest read
 * counts, so a slow older answer cannot put back a value that was just saved. */
export async function loadEffectiveSettings(): Promise<void> {
  newestRead += 1;
  const mine = newestRead;
  try {
    const answer = await runCommand<EffectiveSettings>(EFFECTIVE_COMMAND);
    if (mine === newestRead) {
      setLoaded((current) => (sameSettings(current, answer) ? current : answer));
      setFailed(false);
    }
  } catch (error) {
    if (mine === newestRead) {
      setFailureCode(errorCodeOf(error));
      setFailed(true);
    }
  }
}

/** Whether a new answer holds what the screen shows already; the table is then left as it is. */
function sameSettings(current: EffectiveSettings | null, answer: EffectiveSettings): boolean {
  return current !== null && JSON.stringify(current) === JSON.stringify(answer);
}

/** Saves a number, a switch, a choice or a list of texts of one setting, or forgets the saved value with `null`, and reads
 * the settings again.
 *
 * @throws ApiError if the server refuses the value or cannot write it.
 */
export async function saveSettingValue(
  key: string,
  value: number | boolean | string | string[] | null,
): Promise<void> {
  await runCommand(SET_VALUE_COMMAND, { key, value });
  await loadEffectiveSettings();
}

/** The table a key belongs to: its first part. */
export function groupOf(key: string): string {
  return key.split(KEY_SEPARATOR)[0] ?? key;
}

/** What the parameter does, as the dialog explains it; empty if no text is known for the key. */
export function explanationOf(key: string): string {
  const message = PARAMETER_TEXTS[key];
  return message === undefined ? "" : t(message);
}

/** The settings that match the search text and, if `onlyChanged`, were not left at the default.
 * Every word of the text must hit the key, the value, the heading of its group or the explanation
 * (case does not matter), so "timeout parse" finds `scan.parse_timeout_ms`. */
export function filterSettings(
  all: EffectiveSetting[],
  search: string,
  onlyChanged: boolean,
): EffectiveSetting[] {
  const terms = searchTerms(search);
  return all.filter(
    (setting) =>
      (!onlyChanged || setting.origin !== ORIGIN.default) &&
      matchesAll(
        [
          setting.key,
          setting.value,
          groupTitle(groupOf(setting.key)),
          explanationOf(setting.key),
        ].join(" "),
        terms,
      ),
  );
}

/** The settings by table, the tables sorted alphabetically by the heading the user reads (in the
 * language of the screen); inside a table the settings keep the order they come in. */
export function groupSettings(settings: EffectiveSetting[]): SettingGroup[] {
  const groups = new Map<string, EffectiveSetting[]>();
  for (const setting of settings) {
    const name = groupOf(setting.key);
    groups.set(name, [...(groups.get(name) ?? []), setting]);
  }
  const named = [...groups.entries()].map(([name, entries]) => ({ name, settings: entries }));
  return sortedOptions(named, (group) => groupTitle(group.name));
}

/** The settings in the order of their keys, the start order of the table before a head is pressed. */
export function byKey(settings: EffectiveSetting[]): EffectiveSetting[] {
  return sortedOptions(settings, (setting) => setting.key);
}

/** The heading of a table of the configuration; its own name if no text is known. */
export function groupTitle(name: string): string {
  const key: MessageKey | undefined = GROUP_TEXTS[name];
  return key === undefined ? name : t(key);
}

/** TOML text of a value in the way a person reads it: strings without quotes, lists joined,
 * switches in words, and the unit that the end of the key name tells. */
export function displayValue(setting: EffectiveSetting): string {
  if (setting.hidden) {
    return t(I18N_KEYS.SETTINGS_EFFECTIVE_HIDDEN);
  }
  const text = setting.value;
  if (text === "true" || text === "false") {
    return t(text === "true" ? I18N_KEYS.SETTINGS_EFFECTIVE_ON : I18N_KEYS.SETTINGS_EFFECTIVE_OFF);
  }
  const plain = plainString(text);
  if (plain !== null) {
    return plain;
  }
  const list = plainList(text);
  if (list !== null) {
    return list;
  }
  const unit = UNIT_SUFFIXES.find(([suffix]) => setting.key.endsWith(suffix));
  return unit === undefined ? text : t(unit[1], { value: text });
}

/** The content of a TOML string in quotes; `null` if the text is not one. */
export function plainString(text: string): string | null {
  if (text.startsWith("'") && text.endsWith("'") && text.length > 1) {
    return text.slice(1, text.length - 1);
  }
  try {
    const parsed: unknown = JSON.parse(text);
    return typeof parsed === "string" ? parsed : null;
  } catch {
    return null;
  }
}

/** The strings of a TOML list, joined; `null` if the text is no list of strings. */
function plainList(text: string): string | null {
  try {
    const parsed: unknown = JSON.parse(text);
    if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) {
      return parsed.length === 0 ? NO_VALUE : parsed.join(LIST_SEPARATOR);
    }
  } catch {
    return null;
  }
  return null;
}
