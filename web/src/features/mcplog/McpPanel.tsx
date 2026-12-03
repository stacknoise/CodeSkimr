import { createSignal, For, onMount, Show } from "solid-js";
import { MCP_LOG_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { count, size } from "../projects/format";
import { DAY_MS, LEVEL_FULL, LEVELS } from "./consts";
import { changeMcpSettings, loadMcpSettings, mcpSettings, mcpSettingsFailure } from "./store";
import type { McpSettings } from "./types";
import styles from "../settings/SettingsScreen.module.css";
import { BareButton } from "../../shared/ui/Button";

/** One switch of the tab: a checkbox that changes the setting at once. */
function Switch(props: {
  label: string;
  hint?: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <label class={styles.check} title={props.hint}>
      <input
        type="checkbox"
        checked={props.checked}
        disabled={props.disabled}
        onChange={(event) => {
          props.onChange(event.currentTarget.checked);
          // The box shows the setting, not the click: a change that asks first leaves it as it is.
          event.currentTarget.checked = props.checked;
        }}
      />
      <span>{props.label}</span>
    </label>
  );
}

/** A change that asks first: switching MCP off and keeping full parameters. */
const CONFIRM = { off: "off", full: "full" } as const;
type Confirm = (typeof CONFIRM)[keyof typeof CONFIRM];
const [asking, setAsking] = createSignal<Confirm | null>(null);

/** The words of the question of each change and of the button that agrees. */
const QUESTIONS = {
  off: { text: I18N_KEYS.MCP_SETTINGS_CONFIRM_OFF, yes: I18N_KEYS.MCP_SETTINGS_CONFIRM_OFF_YES },
  full: { text: I18N_KEYS.MCP_SETTINGS_CONFIRM_FULL, yes: I18N_KEYS.MCP_SETTINGS_CONFIRM_FULL_YES },
} as const;

/** What happens when the question is answered with yes. */
function agree(what: Confirm): void {
  setAsking(null);
  void changeMcpSettings(what === CONFIRM.off ? { enabled: false } : { level: LEVEL_FULL });
}

/** The question in the place of the change, with the button that agrees and the one that
 * leaves everything as it is. */
function Question() {
  return (
    <Show when={asking()}>
      {(what) => (
        <div class={styles.note} role="alert">
          <p>{t(QUESTIONS[what()].text)}</p>
          <BareButton class={styles.field} onClick={() => agree(what())}>
            {t(QUESTIONS[what()].yes)}
          </BareButton>{" "}
          <BareButton class={styles.field} onClick={() => setAsking(null)}>
            {t(I18N_KEYS.MCP_SETTINGS_CONFIRM_NO)}
          </BareButton>
        </div>
      )}
    </Show>
  );
}

/** What the log keeps and how much it holds now. */
function Retention(props: { settings: McpSettings }) {
  const language = () => currentLanguage();
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.MCP_SETTINGS_STATS, {
          rows: count(props.settings.rows, language()),
          size: size(props.settings.bytes, language()),
        })}
      </p>
      <p class={styles.note}>
        {t(I18N_KEYS.MCP_SETTINGS_KEEP, {
          days: Math.round(props.settings.keep_ms / DAY_MS),
          count: count(props.settings.keep_count, language()),
          size: size(props.settings.keep_bytes, language()),
        })}
      </p>
    </>
  );
}

/** The levels of the log as radio buttons, each with what it keeps. */
function Levels(props: { settings: McpSettings }) {
  return (
    <fieldset class={styles.levels}>
      <legend>{t(I18N_KEYS.MCP_SETTINGS_LEVEL)}</legend>
      <For each={LEVELS}>
        {(level) => (
          <label class={styles.check} title={t(level.hint)}>
            <input
              type="radio"
              name={LEVEL_GROUP}
              checked={props.settings.level === level.id}
              onChange={(event) => {
                event.currentTarget.checked = props.settings.level === level.id;
                level.id === LEVEL_FULL
                  ? setAsking(CONFIRM.full)
                  : void changeMcpSettings({ level: level.id });
              }}
            />
            <span>
              {t(level.label)} <span class={styles.muted}>{t(level.hint)}</span>
            </span>
          </label>
        )}
      </For>
    </fieldset>
  );
}

/** The name of the group of the radio buttons. */
const LEVEL_GROUP = "mcp-log-level";

/** The master switch and the switches of the two ways. */
function Switches(props: { settings: McpSettings }) {
  return (
    <>
      <Switch
        label={t(I18N_KEYS.MCP_SETTINGS_ENABLED)}
        hint={t(I18N_KEYS.MCP_SETTINGS_ENABLED_HINT)}
        checked={props.settings.enabled}
        onChange={(enabled) =>
          enabled ? void changeMcpSettings({ enabled }) : setAsking(CONFIRM.off)
        }
      />
      <Switch
        label={t(I18N_KEYS.MCP_SETTINGS_STDIO)}
        checked={props.settings.stdio}
        disabled={!props.settings.enabled}
        onChange={(stdio) => void changeMcpSettings({ stdio })}
      />
      <Switch
        label={t(I18N_KEYS.MCP_SETTINGS_HTTP)}
        checked={props.settings.http}
        disabled={!props.settings.enabled}
        onChange={(http) => void changeMcpSettings({ http })}
      />
    </>
  );
}

/** The tab "MCP": the master switch, the switches of the two ways, and what the log keeps
 * (ADR 0131). A change reaches a running client within a second. */
export function McpPanel() {
  onMount(() => void loadMcpSettings());
  return (
    <section class={`${styles.panel} ${styles.narrow}`}>
      <h2>{t(I18N_KEYS.MCP_SETTINGS_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.MCP_SETTINGS_NOTE)}</p>
      <Show when={mcpSettingsFailure()}>
        {(failure) => (
          <p class={styles.note} role="alert">
            {failure().code === null
              ? t(I18N_KEYS.MCP_SETTINGS_FAILED)
              : errorText(failure().code as ErrorCode)}
          </p>
        )}
      </Show>
      <Show when={mcpSettings()}>
        {(settings) => (
          <>
            <Switches settings={settings()} />
            <Question />
            <Levels settings={settings()} />
            <Retention settings={settings()} />
          </>
        )}
      </Show>
      <BareButton class={styles.field} onClick={() => navigate(MCP_LOG_ROUTE.path)}>
        {t(I18N_KEYS.MCP_SETTINGS_OPEN_LOG)}
      </BareButton>
    </section>
  );
}
