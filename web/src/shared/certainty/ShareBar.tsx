import { certainPercent, type Judged } from "./judged";
import styles from "./ShareBar.module.css";

/** The bar of the two shares of a count of references: certain filled, presumed hatched. `label`
 * is what a screen reader says; `thin` is the small variant for a row of a list. */
export function ShareBar(props: { shares: Judged; label: string; thin?: boolean }) {
  const percent = () => certainPercent(props.shares);
  return (
    <div class={props.thin ? styles.thin : styles.bar} role="img" aria-label={props.label}>
      <span class={styles.certain} style={{ width: `${percent()}%` }} />
      <span class={styles.presumed} />
    </div>
  );
}
