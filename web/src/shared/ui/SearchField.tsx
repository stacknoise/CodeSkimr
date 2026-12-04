import styles from "./SearchField.module.css";

/** The search field above a list: a row of its own, at the left and at most 480 px wide. The
 * text narrows the list while the user types; the screen that owns the list keeps the text. */
export function SearchField(props: {
  value: string;
  label: string;
  id?: string;
  onInput: (value: string) => void;
}) {
  return (
    <div class={styles.row}>
      <input
        id={props.id}
        type="search"
        class={styles.field}
        placeholder={props.label}
        aria-label={props.label}
        value={props.value}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </div>
  );
}
