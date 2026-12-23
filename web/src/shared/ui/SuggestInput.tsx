import {
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  Show,
  splitProps,
} from "solid-js";
import { sortedOptions } from "./sortedOptions";
import {
  SUGGEST_KEY,
  SUGGEST_NONE,
  SUGGEST_OWN_PROPS,
  SUGGEST_POPUP,
  SUGGEST_SCROLL,
  SUGGEST_ROLE,
  SUGGEST_STEP,
} from "./consts";
import { cx } from "./cx";
import { useClosing } from "./SwitchMenu";
import { TextInput, type TextInputProps } from "./TextInput";
import styles from "./SuggestInput.module.css";

/** Properties of a suggesting input: those of a `TextInput` (without `list`), the suggestions, and
 * what to do with a chosen one. */
export type SuggestInputProps = Omit<TextInputProps, "list"> & {
  suggestions: readonly string[];
  onPick: (value: string) => void;
};

/** The position after an arrow key: one step, never past either end of the list. */
export function movedTo(marked: number, key: string, count: number): number {
  const step = key === SUGGEST_KEY.down ? SUGGEST_STEP : -SUGGEST_STEP;
  return Math.min(count - SUGGEST_STEP, Math.max(0, marked + step));
}

/** The state of a suggesting input: the sorted entries, whether the list is open, the marked
 * entry, and what the keys and a pick do. */
function useSuggest(suggestions: () => readonly string[], onPick: (value: string) => void) {
  const [open, setOpen] = createSignal(false);
  const [position, setMarked] = createSignal(SUGGEST_NONE);
  const entries = createMemo(() => sortedOptions(suggestions(), (entry) => entry));
  // The marked position never points past the end when the list gets shorter.
  const marked = () => (position() < entries().length ? position() : SUGGEST_NONE);
  const close = () => {
    setOpen(false);
    setMarked(SUGGEST_NONE);
  };
  const pick = (entry: string) => {
    onPick(entry);
    close();
  };
  const onKeyDown = (event: KeyboardEvent) => {
    const chosen = entries()[marked()];
    if (event.key === SUGGEST_KEY.down || event.key === SUGGEST_KEY.up) {
      event.preventDefault();
      setOpen(true);
      setMarked(movedTo(marked(), event.key, entries().length));
    } else if (event.key === SUGGEST_KEY.pick && open() && chosen !== undefined) {
      event.preventDefault();
      pick(chosen);
    }
  };
  const unmark = () => setMarked(SUGGEST_NONE);
  return { open, setOpen, marked, entries, close, pick, onKeyDown, unmark };
}

/** The list under the field: all entries, the marked one highlighted. */
function Entries(props: {
  id: string;
  entries: readonly string[];
  marked: number;
  onPick: (entry: string) => void;
}) {
  const buttons: HTMLElement[] = [];
  // The marked entry scrolls into view when the list is longer than its box.
  createEffect(() => buttons[props.marked]?.scrollIntoView?.(SUGGEST_SCROLL));
  return (
    <div id={props.id} class={styles.list} role={SUGGEST_ROLE.list}>
      <For each={props.entries}>
        {(entry, index) => (
          <button
            type="button"
            ref={(element) => (buttons[index()] = element)}
            id={`${props.id}-${index()}`}
            tabIndex={-1}
            class={cx(styles.option, index() === props.marked && styles.marked)}
            role={SUGGEST_ROLE.option}
            aria-selected={index() === props.marked}
            onClick={() => props.onPick(entry)}
          >
            {entry}
          </button>
        )}
      </For>
    </div>
  );
}

/** A text input that offers values. Unlike a native `<datalist>`, which narrows the list to the
 * entries that match what is already typed (so a field with a chosen value offers only that
 * value), the list always shows ALL suggestions, sorted alphabetically (dropdown rule), whatever
 * the field holds. A press on the field or an arrow key opens it; the arrows mark an entry, Enter
 * picks the marked one; a pick, Esc and a press outside close it. The focus stays in the field. */
export function SuggestInput(props: SuggestInputProps) {
  const [own, rest] = splitProps(props, SUGGEST_OWN_PROPS);
  const suggest = useSuggest(
    () => own.suggestions,
    (value) => own.onPick(value),
  );
  const listId = createUniqueId();
  const shown = () => suggest.open() && suggest.entries().length > 0;
  let root: HTMLDivElement | undefined;
  useClosing(suggest.open, suggest.close, () => root);
  return (
    <div class={styles.root} ref={root}>
      <TextInput
        {...rest}
        role={SUGGEST_ROLE.input}
        aria-expanded={shown()}
        aria-haspopup={SUGGEST_POPUP}
        aria-controls={shown() ? listId : undefined}
        aria-activedescendant={
          shown() && suggest.marked() >= 0 ? `${listId}-${suggest.marked()}` : undefined
        }
        onInput={(event) => {
          suggest.unmark();
          if (typeof rest.onInput === "function") rest.onInput(event);
        }}
        onClick={() => suggest.setOpen(true)}
        onKeyDown={suggest.onKeyDown}
      />
      <Show when={shown()}>
        <Entries
          id={listId}
          entries={suggest.entries()}
          marked={suggest.marked()}
          onPick={suggest.pick}
        />
      </Show>
    </div>
  );
}
