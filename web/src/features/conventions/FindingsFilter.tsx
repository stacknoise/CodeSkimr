import { createSignal, For } from "solid-js";
import { errorText, t } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { RULE_ALL, SEVERITY_ALL } from "./consts";
import { SEVERITY_LABEL } from "./severity";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Button } from "../../shared/ui/Button";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { Select } from "../../shared/ui/Select";
import type { FindingFilter } from "./order";
import type { Severity } from "./types";
import styles from "./FindingsFilter.module.css";
import { TextInput } from "../../shared/ui/TextInput";

const NO_FILTER: FindingFilter = {
  text: "",
  rule: RULE_ALL,
  severity: SEVERITY_ALL,
  language: null,
};
const [filter, setFilter] = createSignal<FindingFilter>(NO_FILTER);

/** What the filter over the findings asks for now. The address holds it (ADR 0157): it is kept for going back, and a click in the sidebar starts with the defaults. */
export const findingFilter = filter;
/** Sets the filter; the address uses it when the screen opens (ADR 0157). */
export const setFindingFilter = setFilter;

/** Whether the filter lets anything out. */
const isFiltering = () =>
  filter().text !== "" ||
  filter().rule !== RULE_ALL ||
  filter().severity !== SEVERITY_ALL ||
  filter().language !== null;

/** The text of a rule in the choice: its code and what it says. */
function ruleText(code: string): string {
  return `${code} · ${errorText(code as ErrorCode)}`;
}

/** The choice of a rule: only the rules that the findings hold, alphabetical. */
function RuleChoice(props: { rules: readonly string[] }) {
  return (
    <Select
      class={styles.select}
      aria-label={t(I18N_KEYS.CONVENTIONS_FILTER_RULE_LABEL)}
      value={filter().rule}
      onChange={(event) => setFilter({ ...filter(), rule: event.currentTarget.value })}
    >
      <option value={RULE_ALL}>{t(I18N_KEYS.CONVENTIONS_FILTER_RULE_ALL)}</option>
      <For each={sortedOptions(props.rules, ruleText)}>
        {(code) => (
          <option value={code} selected={filter().rule === code}>
            {ruleText(code)}
          </option>
        )}
      </For>
    </Select>
  );
}

/** The choice of a severity: only the severities that the findings hold, alphabetical. */
function SeverityChoice(props: { severities: readonly Severity[] }) {
  return (
    <Select
      class={styles.select}
      aria-label={t(I18N_KEYS.CONVENTIONS_FILTER_SEVERITY_LABEL)}
      value={filter().severity}
      onChange={(event) => setFilter({ ...filter(), severity: event.currentTarget.value })}
    >
      <option value={SEVERITY_ALL}>{t(I18N_KEYS.CONVENTIONS_FILTER_SEVERITY_ALL)}</option>
      <For each={sortedOptions(props.severities, (word) => t(SEVERITY_LABEL[word]))}>
        {(word) => (
          <option value={word} selected={filter().severity === word}>
            {t(SEVERITY_LABEL[word])}
          </option>
        )}
      </For>
    </Select>
  );
}

/** The button that clears the filter; it waits while nothing is filtered. */
function ResetButton() {
  return (
    <Button
      disabled={!isFiltering()}
      title={t(
        isFiltering() ? I18N_KEYS.CONVENTIONS_FILTER_RESET : I18N_KEYS.CONVENTIONS_FILTER_RESET_OFF,
      )}
      onClick={() => setFilter(NO_FILTER)}
    >
      {t(I18N_KEYS.CONVENTIONS_FILTER_RESET)}
    </Button>
  );
}

/** The filter row over the table of findings: a search in function and path, a choice of rule and
 * one of severity (alphabetical) and the button that clears both. */
export function FindingsFilter(props: {
  rules: readonly string[];
  severities: readonly Severity[];
  languages: readonly string[];
  shown: number;
  listed: number;
}) {
  return (
    <div class={styles.bar} role="search" aria-label={t(I18N_KEYS.CONVENTIONS_FILTER_LABEL)}>
      <TextInput
        type="search"
        placeholder={t(I18N_KEYS.CONVENTIONS_FILTER_SEARCH)}
        aria-label={t(I18N_KEYS.CONVENTIONS_FILTER_SEARCH)}
        value={filter().text}
        onInput={(event) => setFilter({ ...filter(), text: event.currentTarget.value })}
      />
      <RuleChoice rules={props.rules} />
      <SeverityChoice severities={props.severities} />
      <LanguageSelect
        languages={props.languages}
        value={filter().language}
        onChange={(language) => setFilter({ ...filter(), language })}
      />
      <ResetButton />
      <span class={styles.count}>
        {t(I18N_KEYS.CONVENTIONS_FILTER_COUNT, {
          shown: props.shown,
          listed: props.listed,
        })}
      </span>
    </div>
  );
}
