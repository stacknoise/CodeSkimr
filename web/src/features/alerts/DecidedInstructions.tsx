import { For } from "solid-js";
import { INSTRUCTIONS_ROUTE } from "../../app/consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import { clipEnd } from "../sequence/layout";
import { CLIP_MARK, DECISION, MS_PER_SECOND, TITLE_MAX } from "./consts";
import { decidedInstructions, type Decided } from "./decided";
import styles from "./Drawer.module.css";
import { plainTitle } from "./waiting";
import { whenText } from "./text";

/** The lines of the tab "Dismissed" for instructions a person approved or rejected: the title as
 * plain text, the result and when. */
export function DecidedInstructions(props: { project: number }) {
  return <For each={decidedInstructions(props.project)}>{(entry) => <Line entry={entry} />}</For>;
}

function Line(props: { entry: Decided }) {
  const approved = () => props.entry.result === DECISION.approved;
  return (
    <li class={styles.msg} data-decided-instruction={props.entry.result}>
      <span class={styles.icon}>
        <Icon name={INSTRUCTIONS_ROUTE.icon} size={ICON_SIZE_MEDIUM} />
      </span>
      <div class={styles.text}>
        <b class={styles.symbol}>{clipEnd(plainTitle(props.entry.title), TITLE_MAX, CLIP_MARK)}</b>
        <p class={styles.meta}>
          {t(
            approved()
              ? I18N_KEYS.DECIDED_INSTRUCTION_APPROVED
              : I18N_KEYS.DECIDED_INSTRUCTION_REJECTED,
            {
              when: whenText(props.entry.at, Date.now() / MS_PER_SECOND),
            },
          )}
        </p>
      </div>
    </li>
  );
}
