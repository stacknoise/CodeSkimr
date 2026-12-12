import { createSignal, For, Show } from "solid-js";
import { ARIA_POPUP, ARIA_ROLE } from "./consts";
import { Button } from "./Button";
import { useClosing } from "./SwitchMenu";
import styles from "./SwitchMenu.module.css";

/** One entry of an `ActionMenu`: the text, the tooltip that says what it does, and what it does. */
export interface ActionMenuItem {
  id: string;
  label: string;
  title?: string | undefined;
  onSelect: () => void;
}

/** The entries under the button; a press runs one and then closes the menu. */
function Entries(props: { label: string; items: readonly ActionMenuItem[]; onDone: () => void }) {
  return (
    <div class={styles.menu} role="menu" aria-label={props.label}>
      <For each={props.items}>
        {(entry) => (
          <Button
            small
            role={ARIA_ROLE.menuitem}
            title={entry.title}
            onClick={() => {
              props.onDone();
              entry.onSelect();
            }}
          >
            {entry.label}
          </Button>
        )}
      </For>
    </div>
  );
}

/** Several actions of one kind behind one button, for example "Path" with "Path from here" and
 * "Path to here". A press on an entry runs it and closes the menu; Esc and a press outside close
 * it too. */
export function ActionMenu(props: {
  label: string;
  title?: string | undefined;
  items: readonly ActionMenuItem[];
}) {
  const [open, setOpen] = createSignal(false);
  let root: HTMLDivElement | undefined;
  useClosing(
    open,
    () => setOpen(false),
    () => root,
  );
  return (
    <div class={styles.root} ref={root}>
      <Button
        class={styles.button}
        title={props.title}
        aria-haspopup={ARIA_POPUP.menu}
        aria-expanded={open()}
        onClick={() => setOpen(!open())}
      >
        {props.label}
        <span class={styles.chevron} aria-hidden="true" />
      </Button>
      <Show when={open()}>
        <Entries label={props.label} items={props.items} onDone={() => setOpen(false)} />
      </Show>
    </div>
  );
}
