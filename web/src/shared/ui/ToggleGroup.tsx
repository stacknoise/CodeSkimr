import { For } from "solid-js";
import { BareButton } from "./Button";
import { ARIA_ROLE_GROUP } from "./consts";
import { cx } from "./cx";
import styles from "./ToggleGroup.module.css";

/** One choice of a toggle group: its id and its text. */
export interface ToggleOption<Id extends string | null> {
  id: Id;
  text: string;
  /** Why the choice cannot be taken now; the button is greyed out and says it as its tooltip. */
  off?: string | undefined;
}

/** A row of buttons of which exactly one is pressed. The one look of every such choice. */
export function ToggleGroup<Id extends string | null>(props: {
  label: string;
  options: readonly ToggleOption<Id>[];
  value: Id;
  onChange: (id: Id) => void;
}) {
  return (
    <div class={styles.group} role={ARIA_ROLE_GROUP} aria-label={props.label}>
      <For each={props.options}>
        {(option) => (
          <BareButton
            class={cx(props.value === option.id && styles.on)}
            aria-pressed={props.value === option.id}
            disabled={option.off !== undefined}
            title={option.off}
            onClick={() => props.onChange(option.id)}
          >
            {option.text}
          </BareButton>
        )}
      </For>
    </div>
  );
}
