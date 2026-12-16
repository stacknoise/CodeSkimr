import { children, createEffect, type JSX, splitProps } from "solid-js";
import { SELECT_OWN_PROPS } from "./consts";
import { cx } from "./cx";
import styles from "./Controls.module.css";

/** Properties of a dropdown: those of a `<select>`, and `small` (the height of a toolbar). `class`
 * only places it (margin, width, flex), it never changes the look. */
export type SelectProps = Omit<JSX.SelectHTMLAttributes<HTMLSelectElement>, "ref" | "size"> & {
  small?: boolean;
  ref?: ((element: HTMLSelectElement) => void) | undefined;
};

/** The one dropdown of the UI: the same height, border and font as a button. Fill it with
 * `sortedOptions()` (values are sorted alphabetically). */
export function Select(props: SelectProps) {
  const [own, rest] = splitProps(props, SELECT_OWN_PROPS);
  let element: HTMLSelectElement | undefined;
  const options = children(() => props.children);
  // The value is set before the options exist when they are made by `<For>`; the browser then
  // shows the first option. Setting it again once the options are there (and whenever it changes)
  // makes the dropdown show what the state says. The effect also follows the options, so options
  // that arrive later (loaded asynchronously) set the value again.
  createEffect(() => {
    options();
    const wanted = props.value;
    if (element && wanted !== undefined) {
      element.value = String(wanted);
    }
  });
  return (
    <select
      {...rest}
      ref={(node) => {
        element = node;
        own.ref?.(node);
      }}
      class={cx(styles.select, own.small === true && styles.small, own.class)}
    >
      {options()}
    </select>
  );
}
