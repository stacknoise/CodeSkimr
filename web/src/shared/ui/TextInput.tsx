import { type JSX, Show, splitProps } from "solid-js";
import { AUTOCOMPLETE_OFF, SEARCH_TYPE, TEXT_INPUT_OWN_PROPS, TEXT_TYPE } from "./consts";
import { cx } from "./cx";
import { Button } from "./Button";
import { Icon, type IconName } from "./Icon";
import styles from "./TextInput.module.css";

/** A button inside the field, at its right end (a picker, a helper): an icon without text, so it
 * needs a `label` (its name for screen readers) and a `title` (its tooltip). */
export type TextInputAction = {
  icon: IconName;
  label: string;
  title: string;
  onClick: () => void;
  disabled?: boolean;
};

/** Properties of a text input: those of an `<input>`, and `mono` (code, paths and other values that
 * are read letter by letter). `class` only places it (margin, flex), it never changes the look. */
export type TextInputProps = Omit<JSX.InputHTMLAttributes<HTMLInputElement>, "ref" | "size"> & {
  mono?: boolean;
  action?: TextInputAction;
  ref?: HTMLInputElement | ((element: HTMLInputElement) => void) | undefined;
};

/** The one text input of the UI (also the number, password and search input): 32 px high, the
 * radius of a button, the font of the page. A search field (`type="search"`) has the one common
 * width of all search fields, 320 px; every other input is as wide as its place makes it. With an
 * `action` the field carries an icon button at its right end, inside the frame. */
export function TextInput(props: TextInputProps) {
  const [own, rest] = splitProps(props, TEXT_INPUT_OWN_PROPS);
  const input = (extra?: string) => (
    <input
      {...rest}
      ref={(element) => typeof own.ref === "function" && own.ref(element)}
      autocomplete={rest.autocomplete ?? AUTOCOMPLETE_OFF}
      type={own.type ?? TEXT_TYPE}
      class={cx(
        styles.input,
        own.mono === true && styles.mono,
        own.type === SEARCH_TYPE && !own.action && styles.search,
        own.action && styles.withAction,
        extra,
        !own.action && own.class,
      )}
    />
  );
  return (
    <Show when={own.action} fallback={input()}>
      {(action) => (
        <span class={cx(styles.frame, own.type === SEARCH_TYPE && styles.search, own.class)}>
          {input()}
          <Button
            icon
            small
            class={styles.action}
            aria-label={action().label}
            title={action().title}
            disabled={action().disabled}
            onClick={action().onClick}
          >
            <Icon name={action().icon} />
          </Button>
        </span>
      )}
    </Show>
  );
}
