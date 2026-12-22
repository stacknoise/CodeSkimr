import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { highlightChanges, setHighlightChanges } from "../../shared/live/preference";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import styles from "./LiveChangesPanel.module.css";

/** The choice to mark what a scan changed in the open view (ADR 0275). The views read their data
 * again after a scan whatever is chosen here; the choice is kept in this browser, like the theme. */
export function LiveChangesPanel() {
  return (
    <section class={styles.panel}>
      <h3 class={styles.title}>{t(I18N_KEYS.SETTINGS_LIVE_CHANGES_TITLE)}</h3>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LIVE_CHANGES_NOTE)}</p>
      <ToggleSwitch checked={highlightChanges()} onChange={setHighlightChanges}>
        {t(I18N_KEYS.SETTINGS_LIVE_CHANGES_SWITCH)}
      </ToggleSwitch>
    </section>
  );
}
