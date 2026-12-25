import { createEffect, on, Show } from "solid-js";
import { navigate } from "../../app/router";
import { SETTINGS_ROUTE } from "../../app/consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { MCP_TAB } from "../mcplog/consts";
import { showMcpTab } from "../mcplog/tab";
import { SETTINGS_TAB } from "../settings/consts";
import { showSettingsTab } from "../settings/tab";
import settings from "../settings/SettingsScreen.module.css";
import {
  changeProjectTools,
  clearProjectTools,
  loadProjectTools,
  projectTools,
  projectToolsFailure,
  resetProjectTools,
} from "./projectStore";
import { FailureNote } from "./FailureNote";
import type { ProjectMcpTools } from "./types";
import { ToolGroups } from "./ToolGroups";
import { ToolPreview } from "./ToolPreview";
import styles from "./ToolsPanel.module.css";

/** Opens the tab "Functions" of the MCP settings, where the app sets the upper limit. */
function openAppSettings(): void {
  showSettingsTab(SETTINGS_TAB.mcp);
  showMcpTab(MCP_TAB.tools);
  navigate(SETTINGS_ROUTE.path);
}

/** Whether a writing tool is switched on here but still held off by its older switch. */
function anyOlderOff(): boolean {
  return (projectTools()?.groups ?? []).some((group) =>
    group.tools.some((tool) => tool.older_off === true),
  );
}

/** The switches of the project once they are read: the groups, the preview and the buttons. */
function Loaded(props: { project: number; name: string; tools: ProjectMcpTools }) {
  return (
    <>
      <ToolGroups
        groups={props.tools.groups}
        onChange={(names, on) => void changeProjectTools(props.project, names, on)}
      />
      <ToolPreview
        groups={props.tools.groups}
        title={t(I18N_KEYS.MCP_TOOLS_PREVIEW_PROJECT_TITLE, { name: props.name })}
      />
      <Show when={anyOlderOff()}>
        <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_PROJECT_OLDER_OFF)}</p>
      </Show>
      <div class={styles.actions}>
        <Button disabled={!props.tools.own} onClick={() => void resetProjectTools(props.project)}>
          {t(I18N_KEYS.MCP_TOOLS_PROJECT_RESET)}
        </Button>
        <Button onClick={openAppSettings}>{t(I18N_KEYS.MCP_TOOLS_PROJECT_OPEN_APP)}</Button>
      </div>
    </>
  );
}

/** The tab "MCP" of the project settings (ADR 0295, mock 152): the project refines what the app
 * allows, never more. What the app switched off is grey and cannot be changed here. */
export function ProjectToolsPanel(props: { project: number; name: string }) {
  createEffect(
    on(
      () => props.project,
      (project) => {
        clearProjectTools();
        void loadProjectTools(project);
      },
    ),
  );
  return (
    <section class={`${settings.panel} ${styles.wide}`}>
      <h2>{t(I18N_KEYS.MCP_TOOLS_PROJECT_TITLE, { name: props.name })}</h2>
      <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_PROJECT_NOTE)}</p>
      <FailureNote failure={projectToolsFailure()} />
      <Show when={projectTools()}>
        {(tools) => <Loaded project={props.project} name={props.name} tools={tools()} />}
      </Show>
      <p class={settings.note}>{t(I18N_KEYS.MCP_TOOLS_TIMING)}</p>
    </section>
  );
}
