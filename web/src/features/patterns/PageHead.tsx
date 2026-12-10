import { t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import styles from "./PatternsScreen.module.css";

/** The head of a page of the patterns: the title and the sentence under it. */
export function PageHead(props: { title: MessageKey; subtitle: MessageKey }) {
  return (
    <header>
      <h1>{t(props.title)}</h1>
      <p class={styles.sub}>{t(props.subtitle)}</p>
    </header>
  );
}
