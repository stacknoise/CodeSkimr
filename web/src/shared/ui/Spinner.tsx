import styles from "./Spinner.module.css";

/** The turning ring next to a note that says a check is running. It is only decoration: the note
 * beside it (with `role="status"`) tells the state, so the ring is hidden from assistive technology. */
export function Spinner() {
  return <span class={styles.spinner} aria-hidden="true" />;
}
