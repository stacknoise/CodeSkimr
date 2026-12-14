import { type JSX, splitProps } from "solid-js";
import { AUTOCOMPLETE_OFF, SEARCH_TYPE, TEXT_INPUT_OWN_PROPS, TEXT_TYPE } from "./consts";
import { cx } from "./cx";
import styles from "./TextInput.module.css";

/** Properties of a text input: those of an `<input>`, and `mono` (code, paths and other values that
 * are read letter by letter). `class` only places it (margin, flex), it never changes the look. */
export type TextInputProps = Omit<JSX.InputHTMLAttributes<HTMLInputElement>, "ref" | "size"> & {
  mono?: boolean;
  ref?: HTMLInputElement | ((element: HTMLInputElement) => void) | undefined;
};

/** The one text input of the UI (also the number, password and search input): 32 px high, the
 * radius of a button, the font of the page. A search field (`type="search"`) has the one common
 * width of all search fields, at most 320 px; every other input is as wide as its place makes it. */
export function TextInput(props: TextInputProps) {
  const [own, rest] = splitProps(props, TEXT_INPUT_OWN_PROPS);
  return (
    <input
      {...rest}
      ref={(element) => typeof own.ref === "function" && own.ref(element)}
      autocomplete={rest.autocomplete ?? AUTOCOMPLETE_OFF}
      type={own.type ?? TEXT_TYPE}
      class={cx(
        styles.input,
        own.mono === true && styles.mono,
        own.type === SEARCH_TYPE && styles.search,
        own.class,
      )}
    />
  );
}
