import { type JSX, splitProps } from "solid-js";
import { BUTTON_OWN_PROPS, BUTTON_TYPE, BUTTON_VARIANT } from "./consts";
import { cx } from "./cx";
import styles from "./Controls.module.css";

type Variant = (typeof BUTTON_VARIANT)[keyof typeof BUTTON_VARIANT];

/** Properties of a button: those of a `<button>`, and `small` (the height of a button in a table row
 * or a toolbar) or `icon` (a square with an icon and no text, give it a `title`). `class` only
 * places the button (margin, width, flex), it never changes the look. */
export type ButtonProps = Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, "ref"> & {
  small?: boolean;
  icon?: boolean;
  ref?: ((element: HTMLButtonElement) => void) | undefined;
};

/** The classes of the look: none for `bare`. */
function looks(variant: Variant, small: boolean, icon: boolean): (string | undefined | false)[] {
  if (variant === BUTTON_VARIANT.bare) {
    return [];
  }
  return [styles.button, styles[variant], small && styles.small, icon && styles.icon];
}

/** The base of every button; the named buttons below only choose the look. */
function Base(props: ButtonProps & { variant: Variant }) {
  const [own, rest] = splitProps(props, BUTTON_OWN_PROPS);
  return (
    <button
      type={BUTTON_TYPE}
      {...rest}
      ref={own.ref}
      class={cx(...looks(own.variant, own.small === true, own.icon === true), own.class)}
    >
      {props.children}
    </button>
  );
}

/** The usual button: every button and dropdown of a feature comes from shared/ui (the lint rule
 * `no-restricted-syntax` in eslint.literals.config.js refuses a raw `<button>`), so that one change
 * of Controls.module.css changes all of them. */
export const Button = (props: ButtonProps) => (
  <Base {...props} variant={BUTTON_VARIANT.secondary} />
);

/** The main action of a screen or dialog (one per place). */
export const PrimaryButton = (props: ButtonProps) => (
  <Base {...props} variant={BUTTON_VARIANT.primary} />
);

/** An action that destroys something: red outline. */
export const DangerButton = (props: ButtonProps) => (
  <Base {...props} variant={BUTTON_VARIANT.danger} />
);

/** The confirming action that destroys something: filled red. */
export const DangerFilledButton = (props: ButtonProps) => (
  <Base {...props} variant={BUTTON_VARIANT.dangerFilled} />
);

/** A button with the look of a link, for a name that leads somewhere ("show more"). */
export const LinkButton = (props: ButtonProps) => <Base {...props} variant={BUTTON_VARIANT.link} />;

/** A button that draws nothing itself: for a widget with a look of its own (a tab, an option card,
 * a column head, a segment) that gives it by `class`. A button with a text on it that looks like a
 * button is never bare. */
export const BareButton = (props: ButtonProps) => <Base {...props} variant={BUTTON_VARIANT.bare} />;
