import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import styles from "./NavigationHint.module.css";

/** The hint on the mouse at the right end of a toolbar of a drawing that can be moved and zoomed. */
export function NavigationHint() {
  return <span class={styles.hint}>{t(I18N_KEYS.GRAPH_HINT_NAVIGATION)}</span>;
}
