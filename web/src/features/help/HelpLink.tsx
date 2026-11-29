import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Icon } from "../../shared/ui/Icon";
import { ICON_HELP, ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { NEW_TAB_REL, NEW_TAB_TARGET } from "./consts";
import { manualUrl } from "./helpUrl";
import styles from "./HelpLink.module.css";

/** The button of the top bar that opens the manual in a new tab, in the language of the UI. The
 * manual is part of the program and works without a network (ADR 0127). */
export function HelpLink() {
  return (
    <a
      class={styles.help}
      href={manualUrl(currentLanguage())}
      target={NEW_TAB_TARGET}
      rel={NEW_TAB_REL}
      aria-label={t(I18N_KEYS.APP_HELP)}
      title={t(I18N_KEYS.APP_HELP)}
    >
      <Icon name={ICON_HELP} size={ICON_SIZE_MEDIUM} />
    </a>
  );
}
