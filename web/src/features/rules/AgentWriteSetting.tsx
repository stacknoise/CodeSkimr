import { createEffect, For, on, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, type MessageKey, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Select } from "../../shared/ui/Select";
import {
  architectureWrite,
  architectureWriteFailure,
  changeArchitectureWrite,
  loadArchitectureWrite,
} from "./agentWrite";
import styles from "./AgentWriteSetting.module.css";

/** The values of the setting `architecture.agent_write`, with their words. */
const FULL = "full";
const LABELS: Record<string, MessageKey> = {
  off: I18N_KEYS.ARCH_AGENT_WRITE_OFF,
  strengthen: I18N_KEYS.ARCH_AGENT_WRITE_STRENGTHEN,
  [FULL]: I18N_KEYS.ARCH_AGENT_WRITE_FULL,
};

/** The dropdown of the setting. */
function Choice(props: { project: number }) {
  return (
    <Show when={architectureWrite()}>
      {(setting) => (
        <label class={styles.choice} title={t(I18N_KEYS.ARCH_AGENT_WRITE_HINT)}>
          <span>{t(I18N_KEYS.ARCH_AGENT_WRITE)}</span>
          {/* dropdown-order: from no right to the most, as the setting grows in trust */}
          <Select
            value={setting().agent_write}
            onChange={(event) =>
              void changeArchitectureWrite(props.project, event.currentTarget.value)
            }
          >
            <For each={setting().values}>
              {(value) => (
                <option value={value}>
                  {LABELS[value] === undefined ? value : t(LABELS[value])}
                </option>
              )}
            </For>
          </Select>
        </label>
      )}
    </Show>
  );
}

/** The setting "agents may change layers and rules" of the project (ADR 0188): not at all, only
 * changes that tighten, or all. "All" shows a warning, because an agent may then loosen the rules. */
export function AgentWriteSetting(props: { project: number }) {
  createEffect(
    on(
      () => props.project,
      (project) => void loadArchitectureWrite(project),
    ),
  );
  return (
    <div class={styles.setting}>
      <Choice project={props.project} />
      <Show when={architectureWrite()?.agent_write === FULL}>
        <p class={styles.warning} role="status">
          {t(I18N_KEYS.ARCH_AGENT_WRITE_WARNING)}
        </p>
      </Show>
      <Show when={architectureWriteFailure()}>
        {(failure) => (
          <p class={styles.warning} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.ARCH_AGENT_WRITE_UNSET)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
    </div>
  );
}
