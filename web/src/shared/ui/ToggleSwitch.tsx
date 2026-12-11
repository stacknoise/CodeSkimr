import { type JSX, Show } from "solid-js";
import { ARIA_ROLE } from "./consts";
import { BareButton } from "./Button";
import { cx } from "./cx";
import styles from "./ToggleSwitch.module.css";

/** A switch for a setting that is on or off (docs/design.md). It is a button with the role
 * `switch`, so Tab, Space and Enter and the screen readers work as for any switch; the text next to
 * it is its name and also takes the press. A checkbox stays for a choice in a list or a form that
 * is sent with a button. `class` only places the switch (margin, width). A switch that cannot be
 * pressed is greyed out and says why in `title`. */
export function ToggleSwitch(props: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean | undefined;
  title?: string | undefined;
  class?: string | undefined;
  id?: string | undefined;
  /** The name, when there is no text next to the switch. */
  label?: string | undefined;
  children?: JSX.Element;
}) {
  return (
    <BareButton
      role={ARIA_ROLE.switch}
      class={cx(styles.row, props.class)}
      aria-checked={props.checked}
      aria-disabled={props.disabled === true}
      id={props.id}
      aria-label={props.label}
      title={props.title}
      onClick={() => {
        if (props.disabled !== true) {
          props.onChange(!props.checked);
        }
      }}
    >
      <span class={styles.track}>
        <span class={styles.thumb} />
      </span>
      <Show when={props.children !== undefined}>
        <span class={styles.text}>{props.children}</span>
      </Show>
    </BareButton>
  );
}
