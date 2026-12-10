import { type JSX, splitProps } from "solid-js";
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
  return (
    <select
      {...rest}
      ref={own.ref}
      class={cx(styles.select, own.small === true && styles.small, own.class)}
    >
      {props.children}
    </select>
  );
}
