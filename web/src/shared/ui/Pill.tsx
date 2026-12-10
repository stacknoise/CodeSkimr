import { children, type JSX } from "solid-js";
import { TONE } from "./consts";
import { cx } from "./cx";
import styles from "./Pill.module.css";

/** Meaning of a pill, as in the mocks: `accent` marks a selection, the others a state. */
export type PillTone = (typeof TONE)[keyof typeof TONE];

/** The text of a pill, for its tooltip: a pill in a narrow column is cut, and this is the whole of it. */
function textOf(content: JSX.Element): string {
  const parts = Array.isArray(content) ? content : [content];
  return parts.filter((part) => typeof part === "string" || typeof part === "number").join("");
}

/** The tooltip of a pill: its text, followed by the explanation it was given (if any). */
function tooltipOf(text: string, hint: string | undefined): string | undefined {
  if (text === "") {
    return hint;
  }
  return hint === undefined || hint === "" ? text : `${text}: ${hint}`;
}

/** A small label such as "Selected" or "current". `compact` is for miniatures. In a table cell it is
 * cut with an ellipsis at the edge of its column (global.css) and its tooltip names its whole text. */
export function Pill(props: {
  tone?: PillTone;
  compact?: boolean;
  title?: string;
  children: JSX.Element;
}) {
  const content = children(() => props.children);
  return (
    <span
      data-pill=""
      title={tooltipOf(textOf(content()), props.title)}
      class={cx(styles.pill, styles[props.tone ?? TONE.neutral], props.compact && styles.compact)}
    >
      {content()}
    </span>
  );
}
