import { ESCAPE_KEY } from "../keys/consts";
import { createEffect, createSignal, Index, onCleanup, Show } from "solid-js";
import { useKeydown } from "../keys/keydown";
import { useLayer } from "../keys/layers";
import { ARIA_POPUP, SWITCH_MENU_OUTSIDE_EVENT } from "./consts";
import { Button } from "./Button";
import { ToggleSwitch } from "./ToggleSwitch";
import styles from "./SwitchMenu.module.css";

/** One switch of a `SwitchMenu`. `off` is the reason why it cannot be used now: the row is greyed
 * out and says it as its tooltip. */
export interface SwitchMenuItem {
  id: string;
  label: string;
  checked: boolean;
  onChange: (on: boolean) => void;
  off?: string | undefined;
}

/** How many switches of the items are on and can be pressed. */
export function activeCount(items: readonly SwitchMenuItem[]): number {
  return items.filter((item) => item.checked && item.off === undefined).length;
}

/** Something that holds the menu and its button: an element, or an object that answers for
 * several elements (a menu in a portal stands outside the element of its button). */
export interface MenuArea {
  contains: (node: Node | null) => boolean;
}

/** Closes the menu with Esc and with a press outside it. */
export function useClosing(
  open: () => boolean,
  close: () => void,
  root: () => MenuArea | undefined,
) {
  useLayer(open);
  useKeydown((event) => {
    if (open() && event.key === ESCAPE_KEY) {
      close();
    }
  });
  createEffect(() => {
    if (!open()) {
      return;
    }
    const outside = (event: Event) => {
      if (!root()?.contains(event.target as Node)) {
        close();
      }
    };
    document.addEventListener(SWITCH_MENU_OUTSIDE_EVENT, outside);
    onCleanup(() => document.removeEventListener(SWITCH_MENU_OUTSIDE_EVENT, outside));
  });
}

/** The state of a menu under a button: whether it is open and the element that holds both. It
 * closes with Esc and with a press outside. */
export function useMenu() {
  const [open, setOpen] = createSignal(false);
  let root: HTMLDivElement | undefined;
  useClosing(
    open,
    () => setOpen(false),
    () => root,
  );
  return {
    open,
    setOpen,
    bind: (element: HTMLDivElement) => {
      root = element;
    },
  };
}

/** Several on/off options of a toolbar behind one button, for example "Display (3)": the menu has
 * one switch per row, stays open while switching, and shows an option that cannot be used now
 * greyed out with its reason. `label` is the full text of the button, the caller adds the count
 * (`activeCount`). Shared by the toolbars of the diagrams. */
export function SwitchMenu(props: { label: string; items: readonly SwitchMenuItem[] }) {
  const { open, setOpen, bind } = useMenu();
  return (
    <div class={styles.root} ref={bind}>
      <Button
        small
        class={styles.button}
        aria-haspopup={ARIA_POPUP.dialog}
        aria-expanded={open()}
        onClick={() => setOpen(!open())}
      >
        {props.label}
        <span class={styles.chevron} aria-hidden="true" />
      </Button>
      <Show when={open()}>
        <div class={styles.menu} role="group" aria-label={props.label}>
          <Index each={props.items}>
            {(entry) => (
              <ToggleSwitch
                class={styles.row}
                checked={entry().checked}
                disabled={entry().off !== undefined}
                title={entry().off}
                onChange={entry().onChange}
              >
                {entry().label}
              </ToggleSwitch>
            )}
          </Index>
        </div>
      </Show>
    </div>
  );
}
