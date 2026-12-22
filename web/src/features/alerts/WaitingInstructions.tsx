import { REQUEST } from "../instructions/consts";
import { askToOpen } from "../instructions/state";
import { clipEnd } from "../sequence/layout";
import { For } from "solid-js";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { LinkButton } from "../../shared/ui/Button";
import { ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import styles from "./Drawer.module.css";
import { CLIP_MARK, TITLE_MAX } from "./consts";
import { hideDrawer } from "./store";
import { waitingInstructions, type WaitingEntry } from "./waiting";

/** Opens the page of the instructions with this proposal chosen, and closes the drawer. */
function openInstructions(key: string): void {
  askToOpen({ kind: REQUEST.review, key });
  hideDrawer();
  navigate(INSTRUCTIONS_ROUTE.path);
}

/** The lines of the tab "Open" for instructions that wait for approval: one line for each, with
 * the title of the document as plain text. */
export function WaitingInstructions() {
  return <For each={waitingInstructions()}>{(entry) => <Line entry={entry} />}</For>;
}

function Line(props: { entry: WaitingEntry }) {
  return (
    <li class={`${styles.msg} ${styles.unread}`} data-waiting-instructions="">
      <span class={styles.icon}>
        <Icon name={INSTRUCTIONS_ROUTE.icon} size={ICON_SIZE_MEDIUM} />
      </span>
      <div class={styles.text}>
        <b class={styles.symbol}>{clipEnd(props.entry.title, TITLE_MAX, CLIP_MARK)}</b>
        <p class={styles.sentence}>{t(I18N_KEYS.WAITING_INSTRUCTIONS_LINE)}</p>
        <div class={styles.actions}>
          <LinkButton onClick={() => openInstructions(props.entry.key)}>
            {t(I18N_KEYS.WAITING_INSTRUCTIONS_OPEN)}
          </LinkButton>
        </div>
      </div>
    </li>
  );
}
