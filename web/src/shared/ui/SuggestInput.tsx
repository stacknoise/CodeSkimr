import { createSignal, For, Show, splitProps } from "solid-js";
import { sortedOptions } from "./sortedOptions";
import { SUGGEST_OPEN_KEY, SUGGEST_OWN_PROPS, SUGGEST_ROLE } from "./consts";
import { useClosing } from "./SwitchMenu";
import { TextInput, type TextInputProps } from "./TextInput";
import styles from "./SuggestInput.module.css";

/** Properties of a suggesting input: those of a `TextInput` (without `list`), the suggestions, and
 * what to do with a chosen one. */
export type SuggestInputProps = Omit<TextInputProps, "list"> & {
  suggestions: readonly string[];
  onPick: (value: string) => void;
};

/** A text input that offers values. Unlike a native `<datalist>`, which narrows the list to the
 * entries that match what is already typed (so a field with a chosen value offers only that
 * value), the list always shows ALL suggestions, sorted alphabetically (dropdown rule), whatever
 * the field holds. A press on the field or the arrow key opens it; a pick, Esc and a press outside
 * close it. */
export function SuggestInput(props: SuggestInputProps) {
  const [own, rest] = splitProps(props, SUGGEST_OWN_PROPS);
  const [open, setOpen] = createSignal(false);
  let root: HTMLDivElement | undefined;
  useClosing(
    open,
    () => setOpen(false),
    () => root,
  );
  return (
    <div class={styles.root} ref={root}>
      <TextInput
        {...rest}
        role={SUGGEST_ROLE.input}
        aria-expanded={open()}
        onClick={() => setOpen(true)}
        onKeyDown={(event) => event.key === SUGGEST_OPEN_KEY && setOpen(true)}
      />
      <Show when={open() && own.suggestions.length > 0}>
        <div class={styles.list} role={SUGGEST_ROLE.list}>
          <For each={sortedOptions(own.suggestions, (entry) => entry)}>
            {(entry) => (
              <button
                type="button"
                class={styles.option}
                role={SUGGEST_ROLE.option}
                onClick={() => {
                  own.onPick(entry);
                  setOpen(false);
                }}
              >
                {entry}
              </button>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}
