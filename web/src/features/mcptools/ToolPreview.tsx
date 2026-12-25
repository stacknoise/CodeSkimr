import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { GROUP_LABELS, TOOL_NAME_SEPARATOR } from "./consts";
import type { ToolGroupState, ToolState } from "./types";
import styles from "./ToolPreview.module.css";

/** What an agent really gets of a tool: switched on, and not held off by an older switch. */
function offered(tool: ToolState): boolean {
  return tool.on && tool.older_off !== true;
}

/** The state of a group as one word and the colour of its pill. */
function stateOf(group: ToolGroupState): { text: MessageKey; tone: keyof typeof TONE } {
  const count = group.tools.filter(offered).length;
  if (count === group.tools.length) {
    return { text: I18N_KEYS.MCP_TOOLS_PREVIEW_ON, tone: TONE.good };
  }
  if (count > 0) {
    return { text: I18N_KEYS.MCP_TOOLS_PREVIEW_PARTLY, tone: TONE.warn };
  }
  const byApp = group.tools.every((tool) => tool.locked === true);
  return {
    text: byApp ? I18N_KEYS.MCP_TOOLS_PREVIEW_OFF_APP : I18N_KEYS.MCP_TOOLS_PREVIEW_OFF_PROJECT,
    tone: byApp ? TONE.warn : TONE.neutral,
  };
}

/** The names of the tools of a group that are off, for the line under its name. */
function offNames(group: ToolGroupState): string {
  return group.tools
    .filter((tool) => !offered(tool))
    .map((tool) => tool.name)
    .join(TOOL_NAME_SEPARATOR);
}

/** The tool list an agent reads: one row for each group with its state, and the sum of the tools
 * and of the characters (ADR 0295, mock 153). */
export function ToolPreview(props: { groups: readonly ToolGroupState[]; title: string }) {
  const tools = () => props.groups.flatMap((group) => group.tools.filter(offered));
  const characters = () => tools().reduce((sum, tool) => sum + (tool.chars ?? 0), 0);
  return (
    <section class={styles.preview} aria-label={props.title}>
      <h3>{props.title}</h3>
      <For each={props.groups}>
        {(group) => (
          <div class={styles.row}>
            <div>
              <b>{t(GROUP_LABELS[group.group] ?? I18N_KEYS.MCP_TOOLS_GROUP_OTHER)}</b>
              <div class={styles.sub}>
                {t(I18N_KEYS.MCP_TOOLS_PREVIEW_COUNT, {
                  on: group.tools.filter(offered).length,
                  count: group.tools.length,
                })}
                {offNames(group) === ""
                  ? ""
                  : t(I18N_KEYS.MCP_TOOLS_PREVIEW_OFF_LIST, { tools: offNames(group) })}
              </div>
            </div>
            <Pill tone={stateOf(group).tone}>{t(stateOf(group).text)}</Pill>
          </div>
        )}
      </For>
      <p class={styles.sum}>
        {t(I18N_KEYS.MCP_TOOLS_PREVIEW_SUM, { tools: tools().length, characters: characters() })}
      </p>
    </section>
  );
}
