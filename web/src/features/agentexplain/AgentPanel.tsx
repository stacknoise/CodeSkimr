import { createEffect, on, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { COPY } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { projectBusy } from "../projects/busy";
import { AGENT_WRITE, COUNTS_SEPARATOR } from "./consts";
import { agentSetting, agentSettingFailure, changeAgentWrite, loadAgentSetting } from "./store";
import styles from "./AgentPanel.module.css";

/** The words of the copy button for the state of the last copy. */
function copyLabel(state: string | null): string {
  if (state === COPY.copied) {
    return t(I18N_KEYS.AGENTEXPLAIN_COPIED);
  }
  return t(
    state === COPY.failed ? I18N_KEYS.AGENTEXPLAIN_COPY_FAILED : I18N_KEYS.AGENTEXPLAIN_COPY,
  );
}

/** The order for an agent after a merge to `main`; CodeSkimr cannot wake an agent (ADR 0292). */
function CopyOrder(props: { project: number }) {
  const copier = createCopier();
  return (
    <Button
      title={t(I18N_KEYS.AGENTEXPLAIN_COPY_HINT)}
      onClick={() => copier.copy(t(I18N_KEYS.AGENTEXPLAIN_ORDER, { project: props.project }))}
    >
      {copyLabel(copier.state())}
    </Button>
  );
}

/** The counters of the newest snapshot, or the hint to scan first. */
function Counts() {
  return (
    <Show when={agentSetting()}>
      {(setting) => (
        <Show
          when={setting().counts}
          fallback={<p class={styles.muted}>{t(I18N_KEYS.AGENTEXPLAIN_NO_SCAN)}</p>}
        >
          {(counts) => (
            <p class={styles.muted}>
              {t(I18N_KEYS.AGENTEXPLAIN_COUNTS, { ...counts() })}
              {COUNTS_SEPARATOR}
              {t(I18N_KEYS.AGENTEXPLAIN_KEPT, { count: setting().kept })}
            </p>
          )}
        </Show>
      )}
    </Show>
  );
}

/** The switch and, while it is on, the button that copies the order. */
function Controls(props: { project: number }) {
  const on_ = () => agentSetting()?.agent_write === AGENT_WRITE.on;
  return (
    <div class={styles.row}>
      <ToggleSwitch
        checked={on_()}
        onChange={(checked) =>
          void changeAgentWrite(props.project, checked ? AGENT_WRITE.on : AGENT_WRITE.off)
        }
      >
        <span title={t(I18N_KEYS.AGENTEXPLAIN_SWITCH_HINT)}>
          {t(I18N_KEYS.AGENTEXPLAIN_SWITCH)}
        </span>
      </ToggleSwitch>
      <Show when={on_()}>
        <CopyOrder project={props.project} />
      </Show>
    </div>
  );
}

/** The setting "agents may write explanations" of the project with the counters and the button that
 * copies the order for an agent (ADR 0292). It reads once when it is shown and again after a scan,
 * never on a timer. */
export function AgentPanel(props: { project: number }) {
  createEffect(
    on(
      () => [props.project, projectBusy(props.project)],
      () => void loadAgentSetting(props.project),
    ),
  );
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.AGENTEXPLAIN_TITLE)}>
      <h3>{t(I18N_KEYS.AGENTEXPLAIN_TITLE)}</h3>
      <Show when={agentSetting()}>
        <Controls project={props.project} />
        <Counts />
      </Show>
      <Show when={agentSettingFailure()}>
        {(failure) => (
          <p class={styles.warn} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.AGENTEXPLAIN_FAILED_PANEL)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
    </section>
  );
}
