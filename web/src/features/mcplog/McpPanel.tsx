import { createSignal, For, type JSX, Match, onMount, Show, Switch } from "solid-js";
import { MCP_LOG_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { count, size } from "../projects/format";
import { ANSWERS, DAY_MS, LEVEL_FULL, LEVELS } from "./consts";
import { changeMcpSettings, loadMcpSettings, mcpSettings, mcpSettingsFailure } from "./store";
import type { McpSettings } from "./types";
import styles from "../settings/SettingsScreen.module.css";
import { Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { Pill } from "../../shared/ui/Pill";
import { TONE } from "../../shared/ui/consts";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { TabBar } from "../../shared/ui/TabBar";
import { MCP_TAB, MCP_TAB_PREFIX, type McpTab } from "./consts";
import { Setup } from "./Setup";
import { ToolsPanel } from "../mcptools/ToolsPanel";

/** A change that asks first: switching MCP off and keeping full parameters. */
const CONFIRM = { off: "off", full: "full", answers: "answers" } as const;
type Confirm = (typeof CONFIRM)[keyof typeof CONFIRM];
const [asking, setAsking] = createSignal<Confirm | null>(null);

/** The words of the question of each change and of the button that agrees. */
const QUESTIONS = {
  off: { text: I18N_KEYS.MCP_SETTINGS_CONFIRM_OFF, yes: I18N_KEYS.MCP_SETTINGS_CONFIRM_OFF_YES },
  full: { text: I18N_KEYS.MCP_SETTINGS_CONFIRM_FULL, yes: I18N_KEYS.MCP_SETTINGS_CONFIRM_FULL_YES },
  answers: {
    text: I18N_KEYS.MCP_SETTINGS_CONFIRM_ANSWERS,
    yes: I18N_KEYS.MCP_SETTINGS_CONFIRM_ANSWERS_YES,
  },
} as const;

/** The change that a question stands for. */
const CHANGES = {
  off: { enabled: false },
  full: { level: LEVEL_FULL },
  answers: { answers: ANSWERS.keep },
} as const;

/** What happens when the question is answered with yes. */
function agree(what: Confirm): void {
  setAsking(null);
  void changeMcpSettings(CHANGES[what]);
}

/** The question in the place of the change, with the button that agrees and the one that
 * leaves everything as it is. */
function Question() {
  return (
    <Show when={asking()}>
      {(what) => (
        <div class={styles.note} role="alert">
          <p>{t(QUESTIONS[what()].text)}</p>
          <Button onClick={() => agree(what())}>{t(QUESTIONS[what()].yes)}</Button>{" "}
          <Button onClick={() => setAsking(null)}>{t(I18N_KEYS.MCP_SETTINGS_CONFIRM_NO)}</Button>
        </div>
      )}
    </Show>
  );
}

/** One line of the list: the title and what it does on the left, the control on the right. */
function Row(props: { title: string; hint: string; children: JSX.Element }) {
  return (
    <div class={styles.listRow}>
      <div>
        <b>{props.title}</b>
        <p class={styles.note}>{props.hint}</p>
      </div>
      {props.children}
    </div>
  );
}

/** One switch of the list with its title and what it does. */
function SwitchRow(props: {
  title: string;
  hint: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <Row title={props.title} hint={props.hint}>
      <ToggleSwitch
        label={props.title}
        checked={props.checked}
        disabled={props.disabled}
        onChange={props.onChange}
      />
    </Row>
  );
}

/** The master switch and the switches of the two ways. */
function Switches(props: { settings: McpSettings }) {
  return (
    <>
      <SwitchRow
        title={t(I18N_KEYS.MCP_SETTINGS_ENABLED)}
        hint={t(I18N_KEYS.MCP_SETTINGS_ENABLED_HINT)}
        checked={props.settings.enabled}
        onChange={(enabled) =>
          enabled ? void changeMcpSettings({ enabled }) : setAsking(CONFIRM.off)
        }
      />
      <SwitchRow
        title={t(I18N_KEYS.MCP_SETTINGS_STDIO)}
        hint={t(I18N_KEYS.MCP_SETTINGS_STDIO_HINT)}
        checked={props.settings.stdio}
        disabled={!props.settings.enabled}
        onChange={(stdio) => void changeMcpSettings({ stdio })}
      />
      <SwitchRow
        title={t(I18N_KEYS.MCP_SETTINGS_HTTP)}
        hint={t(I18N_KEYS.MCP_SETTINGS_HTTP_HINT)}
        checked={props.settings.http}
        disabled={!props.settings.enabled}
        onChange={(http) => void changeMcpSettings({ http })}
      />
    </>
  );
}

/** The switch that keeps the answers of new calls (ADR 0273); switching it on asks first. */
function AnswersRow(props: { settings: McpSettings }) {
  return (
    <SwitchRow
      title={t(I18N_KEYS.MCP_SETTINGS_ANSWERS)}
      hint={t(I18N_KEYS.MCP_SETTINGS_ANSWERS_HINT)}
      checked={props.settings.answers === ANSWERS.keep}
      onChange={(keep) =>
        keep ? setAsking(CONFIRM.answers) : void changeMcpSettings({ answers: ANSWERS.discard })
      }
    />
  );
}

/** What the chosen level of the log keeps, in words. */
function levelHint(level: (typeof LEVELS)[number] | undefined): string {
  return level === undefined ? "" : t(level.hint);
}

/** The days the log keeps its calls. */
function keepDays(settings: McpSettings): number {
  return Math.round(settings.keep_ms / DAY_MS);
}

/** Changes the level of the log; the level that keeps full parameters asks first. */
function chooseLevel(id: string): void {
  if (id === LEVEL_FULL) {
    setAsking(CONFIRM.full);
  } else {
    void changeMcpSettings({ level: id as McpSettings["level"] });
  }
}

/** What the log keeps: a dropdown (the levels go from nothing to everything, so they keep their
 * order) and, in words, what the chosen level keeps. */
function LevelRow(props: { settings: McpSettings }) {
  const level = () => LEVELS.find((entry) => entry.id === props.settings.level);
  return (
    <Row title={t(I18N_KEYS.MCP_SETTINGS_LEVEL)} hint={levelHint(level())}>
      <Select
        small
        aria-label={t(I18N_KEYS.MCP_SETTINGS_LEVEL)}
        value={props.settings.level}
        onChange={(event) => chooseLevel(event.currentTarget.value)}
      >
        {/* dropdown-order: the levels go from nothing to everything, not alphabetically */}
        <For each={LEVELS}>
          {(entry) => (
            <option value={entry.id} selected={entry.id === props.settings.level}>
              {t(entry.label)}
            </option>
          )}
        </For>
      </Select>
    </Row>
  );
}

/** How long and how much the log keeps. */
function KeepRow(props: { settings: McpSettings }) {
  const language = () => currentLanguage();
  return (
    <Row
      title={t(I18N_KEYS.MCP_SETTINGS_KEEP_TITLE)}
      hint={t(I18N_KEYS.MCP_SETTINGS_KEEP, {
        days: keepDays(props.settings),
        count: count(props.settings.keep_count, language()),
        size: size(props.settings.keep_bytes, language()),
      })}
    >
      <Pill tone={TONE.neutral}>
        {t(I18N_KEYS.MCP_SETTINGS_KEEP_DAYS, { days: keepDays(props.settings) })}
      </Pill>
    </Row>
  );
}

/** How much the log holds now, and the button that opens it. */
function LogRow(props: { settings: McpSettings }) {
  const language = () => currentLanguage();
  return (
    <Row
      title={t(I18N_KEYS.MCP_SETTINGS_LOG_TITLE)}
      hint={t(I18N_KEYS.MCP_SETTINGS_STATS, {
        rows: count(props.settings.rows, language()),
        size: size(props.settings.bytes, language()),
      })}
    >
      <Button onClick={() => navigate(MCP_LOG_ROUTE.path)}>
        {t(I18N_KEYS.MCP_SETTINGS_OPEN_LOG)}
      </Button>
    </Row>
  );
}

/** The list of the switches and of what the log keeps. */
function Settings() {
  return (
    <section class={`${styles.panel} ${styles.listPanel}`}>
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
          <div class={styles.list}>
            <Switches settings={settings()} />
            <Question />
            <LevelRow settings={settings()} />
            <AnswersRow settings={settings()} />
            <KeepRow settings={settings()} />
            <LogRow settings={settings()} />
          </div>
        )}
      </Show>
    </section>
  );
}

/** The tab "MCP" of the settings (ADR 0131) with its two tabs: "Set up MCP", the master switch,
 * the switches of the two ways and what the log keeps, and "Set up an agent" (ADR 0248), the
 * texts for the files of an agent. A change reaches a running client within a second. */
export function McpPanel() {
  onMount(() => void loadMcpSettings());
  const [tab, setTab] = createSignal<McpTab>(MCP_TAB.mcp);
  const tabs = () => [
    { id: MCP_TAB.mcp, label: t(I18N_KEYS.MCP_SETTINGS_TAB_MCP) },
    { id: MCP_TAB.agent, label: t(I18N_KEYS.MCP_SETTINGS_TAB_AGENT) },
    { id: MCP_TAB.tools, label: t(I18N_KEYS.MCP_SETTINGS_TAB_TOOLS) },
  ];
  return (
    <>
      <TabBar
        tabs={tabs()}
        current={tab()}
        idPrefix={MCP_TAB_PREFIX}
        label={t(I18N_KEYS.MCP_SETTINGS_TABS_LABEL)}
        onSelect={setTab}
      />
      <Switch>
        <Match when={tab() === MCP_TAB.agent}>
          <Setup />
        </Match>
        <Match when={tab() === MCP_TAB.tools}>
          <ToolsPanel />
        </Match>
        <Match when={true}>
          <Settings />
        </Match>
      </Switch>
    </>
  );
}
