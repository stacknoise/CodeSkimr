import { For } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Select } from "../../shared/ui/Select";
import { ALL, ORIGIN_LABELS, SCOPE_KINDS, SEARCH_ID, STATUS_LABELS } from "./consts";
import type { InstructionFilter } from "./types";
import styles from "./Instructions.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** One dropdown of the filter: "all" first, then the choices in the order they are given. */
function Choice(props: {
  label: MessageKey;
  value: string;
  options: readonly { id: string; label: MessageKey }[];
  onChange: (value: string) => void;
}) {
  return (
    <label class={styles.choice}>
      <span>{t(props.label)}</span>
      <Select value={props.value} onChange={(event) => props.onChange(event.currentTarget.value)}>
        <option value={ALL}>{t(I18N_KEYS.INSTR_FILTER_ALL)}</option>
        <For each={sortedOptions(props.options, (option) => t(option.label))}>
          {(option) => <option value={option.id}>{t(option.label)}</option>}
        </For>
      </Select>
    </label>
  );
}

/** The words of a map of ids to words as the list of choices of a dropdown. */
function choicesOf(words: Record<string, MessageKey>): { id: string; label: MessageKey }[] {
  return Object.entries(words).map(([id, label]) => ({ id, label }));
}

/** The filter above the table: what it applies to, the status, who wrote it and a search. */
export function Filters(props: {
  filter: InstructionFilter;
  onChange: (next: InstructionFilter) => void;
}) {
  const set = (part: Partial<InstructionFilter>) => props.onChange({ ...props.filter, ...part });
  return (
    <div class={styles.filters}>
      <Choice
        label={I18N_KEYS.INSTR_FILTER_SCOPE}
        value={props.filter.scope}
        options={SCOPE_KINDS}
        onChange={(scope) => set({ scope })}
      />
      <Choice
        label={I18N_KEYS.INSTR_FILTER_STATUS}
        value={props.filter.status}
        options={choicesOf(STATUS_LABELS)}
        onChange={(status) => set({ status })}
      />
      <Choice
        label={I18N_KEYS.INSTR_FILTER_ORIGIN}
        value={props.filter.origin}
        options={choicesOf(ORIGIN_LABELS)}
        onChange={(origin) => set({ origin })}
      />
      <TextInput
        id={SEARCH_ID}
        type="search"
        placeholder={t(I18N_KEYS.INSTR_FILTER_SEARCH)}
        aria-label={t(I18N_KEYS.INSTR_FILTER_SEARCH)}
        value={props.filter.search}
        onInput={(event) => set({ search: event.currentTarget.value })}
      />
    </div>
  );
}
