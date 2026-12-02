import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { CODE, LAYER_RULE_CODE, LIMIT_UNIT } from "./consts";
import type { RuleSetting } from "./types";

/** What each rule checks, in words. */
const MEANING: Readonly<Record<string, MessageKey>> = {
  [CODE.literals]: I18N_KEYS.CONVENTIONS_RULE_CHK_101,
  [CODE.duplicate]: I18N_KEYS.CONVENTIONS_RULE_CHK_102,
  [LAYER_RULE_CODE]: I18N_KEYS.CONVENTIONS_RULE_CHK_103,
  [CODE.lines]: I18N_KEYS.CONVENTIONS_RULE_CHK_104,
  [CODE.complexity]: I18N_KEYS.CONVENTIONS_RULE_CHK_105,
  [CODE.parameters]: I18N_KEYS.CONVENTIONS_RULE_CHK_106,
  [CODE.constructor]: I18N_KEYS.CONVENTIONS_RULE_CHK_106_CONSTRUCTOR,
};

/** The unit of a limit, as the words around its number. */
const UNIT_WORDS: Readonly<Record<string, MessageKey>> = {
  [LIMIT_UNIT.lines]: I18N_KEYS.CONVENTIONS_UNIT_LINES,
  [LIMIT_UNIT.percent]: I18N_KEYS.CONVENTIONS_UNIT_PERCENT,
  [LIMIT_UNIT.count]: I18N_KEYS.CONVENTIONS_UNIT_COUNT,
};

/** What the rule with this code checks; empty for a code the screen does not know. */
export function meaningOf(code: string): string {
  const key = MEANING[code];
  return key === undefined ? "" : t(key);
}

/** A number of a rule with its unit, such as "40 lines"; just the number for a rule without one. */
export function limitText(rule: RuleSetting, value: number | null): string {
  const key = UNIT_WORDS[rule.unit];
  if (value === null) {
    return "";
  }
  return key === undefined
    ? value.toLocaleString(currentLanguage())
    : t(key, { value: value.toLocaleString(currentLanguage()) });
}
