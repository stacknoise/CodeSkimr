import { REASON_JOIN, REASON_LINES } from "./consts";
import { For } from "solid-js";
import { Select } from "./Select";
import { sortedOptions } from "./sortedOptions";
import styles from "./ChoiceSelect.module.css";

/** One choice of a `ChoiceSelect`: its id and its text. */
export interface ChoiceOption<Id extends string> {
  id: Id;
  text: string;
  /** Why the choice cannot be taken now; it is greyed out and says it as its tooltip. */
  off?: string | undefined;
}

/** The reasons of the greyed-out choices: a tooltip on an `<option>` is not shown by most
 * browsers, so the label and the dropdown carry them as well. */
function reasonsOf(options: readonly ChoiceOption<string>[]): string | undefined {
  return (
    options
      .filter((option) => option.off !== undefined)
      .map((option) => [option.text, option.off].join(REASON_JOIN))
      .join(REASON_LINES) || undefined
  );
}

/** A labelled dropdown for a group of more than one choice (UI principle of 2026-12-07, the
 * buttons of `ToggleGroup` stay for the few cases named in docs/design.md). The values are sorted
 * alphabetically; `ordered` keeps the given order where a fixed order is the natural one (numbers,
 * "all" first). The label stands in front of the dropdown, vertically centred. */
export function ChoiceSelect<Id extends string>(props: {
  label: string;
  options: readonly ChoiceOption<Id>[];
  value: Id;
  onChange: (id: Id) => void;
  ordered?: boolean;
  /** Why the whole dropdown cannot be used now; it is greyed out and says it as its tooltip. */
  off?: string | undefined;
}) {
  const shown = () =>
    props.ordered === true ? props.options : sortedOptions(props.options, (option) => option.text);
  return (
    <label class={styles.choice} title={props.off ?? reasonsOf(props.options)}>
      {props.label}
      <Select
        small
        aria-label={props.label}
        title={props.off ?? reasonsOf(props.options)}
        disabled={props.off !== undefined}
        value={props.value}
        onChange={(event) => props.onChange(event.currentTarget.value as Id)}
      >
        {/* dropdown-order: `shown()` sorts with sortedOptions(), `ordered` is the caller's reason */}
        <For each={shown()}>
          {(option) => (
            <option
              value={option.id}
              selected={option.id === props.value}
              disabled={option.off !== undefined}
              title={option.off}
            >
              {option.text}
            </option>
          )}
        </For>
      </Select>
    </label>
  );
}
