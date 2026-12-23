import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import {
  CHOICE_OPTIONS,
  FLOAT_PATTERN,
  INT_PATTERN,
  EMPTY_TEXT_LINE,
  LIST_LINE_BREAK,
  LIST_OPEN,
  SWITCH_OFF,
  SWITCH_ON,
  VALUE_KIND,
} from "./consts";

/** One of the kinds of value the dialog edits. */
export type ValueKind = (typeof VALUE_KIND)[keyof typeof VALUE_KIND];

/** The kind of the value of the setting `key` from the TOML text of its default: one of a fixed
 * set of words, a list, a switch, a whole number or a number with a fraction. */
export function kindOf(defaultText: string, key: string): ValueKind {
  if (key in CHOICE_OPTIONS) {
    return VALUE_KIND.choice;
  }
  if (defaultText.startsWith(LIST_OPEN)) {
    return VALUE_KIND.list;
  }
  if (defaultText === SWITCH_ON || defaultText === SWITCH_OFF) {
    return VALUE_KIND.switch;
  }
  return INT_PATTERN.test(defaultText) ? VALUE_KIND.int : VALUE_KIND.float;
}

/** The words that name a kind in the hint under the field and in the message about a bad entry. */
export const KIND_TEXTS: Record<ValueKind, MessageKey> = {
  switch: I18N_KEYS.SETTINGS_SETTING_KIND_SWITCH,
  int: I18N_KEYS.SETTINGS_SETTING_KIND_INT,
  float: I18N_KEYS.SETTINGS_SETTING_KIND_FLOAT,
  list: I18N_KEYS.SETTINGS_SETTING_KIND_LIST,
  choice: I18N_KEYS.SETTINGS_SETTING_KIND_CHOICE,
};

/** The entries of a list given as TOML text; empty if the text is no list of strings. The server
 * writes and shows a list as a JSON array of strings (`UiValue::toml_text` in `ui_settings.rs`), which
 * is also valid TOML, so both sides share this format and `JSON.parse` reads it. */
export function listEntries(text: string): string[] {
  try {
    const parsed: unknown = JSON.parse(text);
    if (Array.isArray(parsed) && parsed.every((item) => typeof item === "string")) {
      return parsed;
    }
  } catch {
    return [];
  }
  return [];
}

/** The text of the field for a list: one entry per line. */
export function listToLines(text: string): string {
  return listEntries(text)
    .map((entry) => (entry === "" ? EMPTY_TEXT_LINE : entry))
    .join(LIST_LINE_BREAK);
}

/** The entries the lines of the field stand for: trimmed, without empty lines and repeats; two
 * quotes alone stand for the empty text. */
export function linesToList(text: string): string[] {
  const entries = text
    .split(LIST_LINE_BREAK)
    .map((line) => line.trim())
    .filter((line) => line !== "")
    .map((line) => (line === EMPTY_TEXT_LINE ? "" : line));
  return [...new Set(entries)];
}

/** The value the field text stands for, or `null` if the text is no value of the kind. */
export function parseEntry(kind: ValueKind, text: string): number | boolean | null {
  const trimmed = text.trim();
  if (kind === VALUE_KIND.list || kind === VALUE_KIND.choice) {
    return null;
  }
  if (kind === VALUE_KIND.switch) {
    return trimmed === SWITCH_ON ? true : trimmed === SWITCH_OFF ? false : null;
  }
  const pattern = kind === VALUE_KIND.int ? INT_PATTERN : FLOAT_PATTERN;
  return pattern.test(trimmed) ? Number(trimmed) : null;
}
