import { For, Show } from "solid-js";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { Select } from "../../shared/ui/Select";
import { AGENT_WRITE, AGENT_WRITE_LABELS } from "./consts";
import { agentWriteFailure, agentWriteSetting, changeAgentWrite } from "./store";
import styles from "./Instructions.module.css";

/** The setting "agents may write" of the project (`instructions.agent_write`): not at all, only
 * proposals, or directly. Direct writing shows a warning, because text of an agent for all agents
 * then counts as approved without a review. */
export function AgentWrite(props: { project: number }) {
  return (
    <div class={styles.setting}>
      <Show when={agentWriteSetting()}>
        {(setting) => (
          <label class={styles.choice} title={t(I18N_KEYS.INSTR_AGENT_WRITE_HINT)}>
            <span>{t(I18N_KEYS.INSTR_AGENT_WRITE)}</span>
            {/* dropdown-order: from no right to the most, as the setting grows in trust */}
            <Select
              value={setting().agent_write}
              onChange={(event) => void changeAgentWrite(props.project, event.currentTarget.value)}
            >
              <For each={setting().values}>
                {(value) => (
                  <option value={value}>
                    {AGENT_WRITE_LABELS[value] === undefined ? value : t(AGENT_WRITE_LABELS[value])}
                  </option>
                )}
              </For>
            </Select>
          </label>
        )}
      </Show>
      <Show when={agentWriteSetting()?.agent_write === AGENT_WRITE.direct}>
        <p class={`${styles.warning} ${styles.settingWarning}`} role="status">
          {t(I18N_KEYS.INSTR_AGENT_WRITE_WARNING)}
        </p>
      </Show>
      <Show when={agentWriteFailure()}>
        {(failure) => (
          <p class={`${styles.warning} ${styles.settingWarning}`} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.INSTR_AGENT_WRITE_UNSET)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
    </div>
  );
}
