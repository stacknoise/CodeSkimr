import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { ACTION_ID, COLUMN_ATTRIBUTE } from "./consts";
import styles from "./ActionHead.module.css";

/** The head of the column of buttons after the resizable columns. It is a column of the layout, so the user can move or hide it. Every such column carries the
 * same text, so a column with functions is recognised at once (docs/ui.md). */
export function ActionHead() {
  return (
    <th scope="col" class={styles.action} {...{ [COLUMN_ATTRIBUTE]: ACTION_ID }}>
      {t(I18N_KEYS.TABLE_COLUMN_ACTIONS)}
    </th>
  );
}
