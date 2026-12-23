import { For } from "solid-js";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { openProject } from "../../shared/project/active";
import { LinkButton } from "../../shared/ui/Button";
import { ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import { REQUEST } from "../instructions/consts";
import { askToOpen } from "../instructions/state";
import styles from "./Drawer.module.css";
import { otherProjectsWaiting, type OtherProject } from "./others";

/** Opens the project and its page of the instructions, on the proposals that wait. */
function openThere(entry: OtherProject): void {
  openProject(entry.project);
  askToOpen({ kind: REQUEST.review });
  navigate(INSTRUCTIONS_ROUTE.path);
}

/** The lines of the tab "Open" for other projects with instructions that wait: the name of the
 * project and the number, never a title or a text. */
export function OtherProjects() {
  return <For each={otherProjectsWaiting()}>{(entry) => <Line entry={entry} />}</For>;
}

function Line(props: { entry: OtherProject }) {
  return (
    <li class={`${styles.msg} ${styles.unread}`} data-other-project={props.entry.project}>
      <span class={styles.icon}>
        <Icon name={INSTRUCTIONS_ROUTE.icon} size={ICON_SIZE_MEDIUM} />
      </span>
      <div class={styles.text}>
        <b class={styles.symbol}>{props.entry.name}</b>
        <p class={styles.sentence}>
          {t(I18N_KEYS.OTHER_WAITING_LINE, { count: props.entry.waiting })}
        </p>
        <div class={styles.actions}>
          <LinkButton onClick={() => openThere(props.entry)}>
            {t(I18N_KEYS.OTHER_WAITING_OPEN)}
          </LinkButton>
        </div>
      </div>
    </li>
  );
}
