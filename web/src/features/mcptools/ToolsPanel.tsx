import { onMount, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import settings from "../settings/SettingsScreen.module.css";
import { appTools, appToolsFailure, changeAppTools, loadAppTools } from "./store";
import { FailureNote } from "./FailureNote";
import { ToolGroups } from "./ToolGroups";
import { ToolPreview } from "./ToolPreview";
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
      <FailureNote failure={appToolsFailure()} />
      <Show when={appTools()}>
        {(tools) => (
          <>
            <ToolGroups
              groups={tools().groups}
              onChange={(names, on) => void changeAppTools(names, on)}
            />
            <ToolPreview groups={tools().groups} title={t(I18N_KEYS.MCP_TOOLS_PREVIEW_APP_TITLE)} />
          </>
        )}
      </Show>
      <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_TIMING)}</p>
    </section>
  );
}
