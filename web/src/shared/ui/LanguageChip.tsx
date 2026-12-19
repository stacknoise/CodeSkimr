import { createEffect } from "solid-js";
import { languageColor } from "../theme/languageColors";
import { LANGUAGE_COLOR_PROPERTY } from "../theme/consts";
import { cx } from "./cx";
import styles from "./LanguageChip.module.css";

/** Puts the colour the user chose for a language on `element`, or takes it off for the theme. */
export function useLanguageColor(element: HTMLElement, id: () => string): void {
  createEffect(() => {
    const color = languageColor(id());
    if (color === undefined) {
      element.style.removeProperty(LANGUAGE_COLOR_PROPERTY);
    } else {
      element.style.setProperty(LANGUAGE_COLOR_PROPERTY, color);
    }
  });
}

/** The chip of a language (short name or full name). It has the colour chosen in the settings,
 * everywhere a language chip is shown. `class` adds the layout of the place it is used in. */
export function LanguageChip(props: {
  id: string;
  title?: string;
  class?: string;
  children: string;
}) {
  return (
    <span
      class={cx(styles.chip, props.class)}
      title={props.title}
      ref={(element) => useLanguageColor(element, () => props.id)}
    >
      {props.children}
    </span>
  );
}
