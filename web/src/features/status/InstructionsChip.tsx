import { Show } from "solid-js";
import { INSTRUCTIONS_ROUTE, STATUS_DOT } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { AGENT_WRITE } from "../instructions/consts";
import { agentWriteSetting } from "../instructions/store";
import { BareButton } from "../../shared/ui/Button";
import styles from "./StatusBar.module.css";

/** The chip of the status bar that warns while agents write instructions for all agents without a
 * review (the setting `direct`, ADR 0153). It is not there for the other values; a click opens the
 * page of the instructions, where the setting is. */
export function InstructionsChip() {
  return (
    <Show
      when={activeProject() !== null && agentWriteSetting()?.agent_write === AGENT_WRITE.direct}
    >
      <BareButton
        class={`${styles.chip} ${styles.chipOff}`}
        title={t(I18N_KEYS.INSTR_AGENT_WRITE_DIRECT_CHIP_HINT)}
        onClick={() => navigate(INSTRUCTIONS_ROUTE.path)}
      >
        {STATUS_DOT} {t(I18N_KEYS.INSTR_AGENT_WRITE_DIRECT_CHIP)}
      </BareButton>
    </Show>
  );
}
