import { onMount, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import settings from "../settings/SettingsScreen.module.css";
import { appTools, appToolsFailure, changeAppTools, loadAppTools } from "./store";
import { ToolGroups } from "./ToolGroups";
import styles from "./ToolsPanel.module.css";

/** The tab "Functions" of the MCP settings (ADR 0295, mock 151): which tools agents may use at
 * all on this machine. It is the upper limit for every project, which can only switch off more.
 * A change to a tool that is switched off reaches a running agent with its next call. */
export function ToolsPanel() {
  onMount(() => void loadAppTools());
  return (
    <section class={`${settings.panel} ${styles.wide}`}>
      <h2>{t(I18N_KEYS.MCP_TOOLS_TITLE)}</h2>
      <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_NOTE)}</p>
      <Show when={appToolsFailure()}>
        {(failure) => (
          <p class={settings.note} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_TOOLS_FAILED)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
      <Show when={appTools()}>
        {(tools) => (
          <ToolGroups
            groups={tools().groups}
            onChange={(names, on) => void changeAppTools(names, on)}
          />
        )}
      </Show>
      <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_TIMING)}</p>
    </section>
  );
}
