import type { JSX } from "solid-js";
import { cx } from "./cx";
import styles from "./FoldSummary.module.css";

/** The head of a native `details` area with the arrow of rule 5a in docs/design.md: a triangle that points
 * right when the area is folded and down when it is open. `class` adds the colours or spacing of the screen. */
export function FoldSummary(props: { class?: string | undefined; children: JSX.Element }) {
  return (
    <summary class={cx(styles.summary, props.class)}>
      <span class={styles.arrow} aria-hidden="true" />
      {props.children}
    </summary>
  );
}
