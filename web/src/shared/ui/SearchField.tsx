import { SEARCH_TYPE } from "./consts";
import styles from "./SearchField.module.css";
import { TextInput } from "./TextInput";

/** The search field above a list: a row of its own, at the left, with the common width of all
 * search fields. The text narrows the list while the user types; the screen that owns the list
 * keeps the text. */
export function SearchField(props: {
  value: string;
  label: string;
  id?: string;
  onInput: (value: string) => void;
}) {
  return (
    <div class={styles.row}>
      <TextInput
        id={props.id}
        type={SEARCH_TYPE}
        placeholder={props.label}
        aria-label={props.label}
        value={props.value}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </div>
  );
}
