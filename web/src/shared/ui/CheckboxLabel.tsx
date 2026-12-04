import type { JSX } from "solid-js";

/** A checkbox with its text inside one label; `class` is the style of the screen it stands on. */
export function CheckboxLabel(props: {
  class: string | undefined;
  checked: boolean;
  onChange: (checked: boolean) => void;
  children: JSX.Element;
}) {
  return (
    <label class={props.class}>
      <input
        type="checkbox"
        checked={props.checked}
        onChange={(event) => props.onChange(event.currentTarget.checked)}
      />
      {props.children}
    </label>
  );
}
