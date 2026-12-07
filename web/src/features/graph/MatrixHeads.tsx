import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { FOLD_MARK, ITEM } from "./consts";
import type { MatrixItem } from "./matrixNames";
import styles from "./Matrix.module.css";

/** The mark in front of a folder's name: closed or open. */
function foldMark(item: MatrixItem): string {
  return item.kind === ITEM.open ? FOLD_MARK.open : FOLD_MARK.closed;
}

/** The tooltip of the head of a folder: what pressing it does. */
function foldTitle(item: MatrixItem): string {
  const key =
    item.kind === ITEM.open
      ? I18N_KEYS.GRAPH_MATRIX_FOLDER_CLOSE
      : I18N_KEYS.GRAPH_MATRIX_FOLDER_OPEN;
  return t(key, { path: item.title, count: item.size });
}

/** The name of a row or a column: the button that folds a folder, or the one that puts a module in the
 * focus. Both have the full name as their tooltip. */
export function HeadName(props: {
  item: MatrixItem;
  onFold: (key: string) => void;
  onFocus: (name: string) => void;
}) {
  const folder = () => props.item.kind !== ITEM.module;
  const text = () =>
    folder()
      ? foldTitle(props.item)
      : t(I18N_KEYS.GRAPH_MATRIX_FOCUS_HEAD, { name: props.item.title });
  return (
    <BareButton
      class={cx(styles.headName, folder() && styles.folderName)}
      title={text()}
      aria-label={text()}
      aria-expanded={folder() ? props.item.kind === ITEM.open : undefined}
      onClick={() => (folder() ? props.onFold(props.item.key) : props.onFocus(props.item.key))}
    >
      <Show when={folder()}>{foldMark(props.item)} </Show>
      {props.item.label}
      <Show when={props.item.kind === ITEM.folder}>
        <span class={styles.count}> {props.item.size}</span>
      </Show>
    </BareButton>
  );
}
