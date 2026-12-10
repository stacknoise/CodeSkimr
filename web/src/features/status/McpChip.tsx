import { Show } from "solid-js";
import { MCP_LOG_ROUTE, STATUS_DOT } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { mcpSettings } from "../mcplog/store";
import { BareButton } from "../../shared/ui/Button";
import styles from "./StatusBar.module.css";

/** Whether MCP answers at all: the main switch and at least one way are on (ADR 0131). */
function mcpIsOn(): boolean {
  const settings = mcpSettings();
  return settings !== null && settings.enabled && (settings.stdio || settings.http);
}

/** The chip of the status bar that tells whether MCP is on; a click opens the MCP log. It stays
 * away until the server has answered once, and it is striking while MCP is off. */
export function McpChip() {
  return (
    <Show when={mcpSettings() !== null}>
      <BareButton
        class={cx(styles.chip, !mcpIsOn() && styles.chipOff)}
        title={t(mcpIsOn() ? I18N_KEYS.MCP_LOG_CHIP_ON_HINT : I18N_KEYS.MCP_LOG_CHIP_OFF_HINT)}
        onClick={() => navigate(MCP_LOG_ROUTE.path)}
      >
        {STATUS_DOT} {t(mcpIsOn() ? I18N_KEYS.MCP_LOG_CHIP_ON : I18N_KEYS.MCP_LOG_CHIP_OFF)}
      </BareButton>
    </Show>
  );
}
