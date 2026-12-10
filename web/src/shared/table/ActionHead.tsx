import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import styles from "./ActionHead.module.css";

/** The head of the column of buttons after the resizable columns. Every such column carries the
 * same text, so a column with functions is recognised at once (docs/ui.md). */
export function ActionHead() {
  return (
    <th scope="col" class={styles.action}>
      {t(I18N_KEYS.TABLE_COLUMN_ACTIONS)}
    </th>
  );
}
