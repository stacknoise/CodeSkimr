import { For, Match, Show, Switch } from "solid-js";
import { currentLanguage, isLanguage, setLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { uiConfig, type UiConfig } from "../../shared/settings/ui-config";
import { activeTheme, chosenTheme, followSystem, selectTheme } from "../../shared/theme/theme";
import { THEMES } from "../../shared/theme/tokens";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { cx } from "../../shared/ui/cx";
import {
  FOLLOW_SYSTEM_ID,
  LANGUAGE_FIELD_ID,
  LANGUAGE_NAME_KEYS,
  SETTINGS_PANEL_ID,
  SETTINGS_SEARCH_ID,
  SETTINGS_TAB,
  SETTINGS_TAB_ID_PREFIX,
  SETTINGS_TAB_STOP,
  SETTINGS_TABS,
  TAB_ROLE,
} from "./consts";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import styles from "./SettingsScreen.module.css";
import { CredentialsPanel } from "./CredentialsPanel";
import { ConfigSourcesPanel, EffectivePanel } from "./EffectivePanel";
import { SearchField } from "../../shared/ui/SearchField";
import { effectiveSearch, setEffectiveSearch } from "./effective";
import { settingsTab, showSettingsTab } from "./tab";
import { ThirdPartyPanel } from "./ThirdPartyPanel";
import { IndexerMemoryPanel } from "./IndexerMemoryPanel";
import { IndexersPanel } from "./IndexersPanel";
import { AutostartPanel } from "./AutostartPanel";
import { AiPanel } from "./AiPanel";
import { McpPanel } from "../mcplog/McpPanel";
import { EditorsPanel } from "./EditorsPanel";
import { LogPanel } from "./LogPanel";
import { LanguageColorsPanel } from "./LanguageColorsPanel";
import { LiveChangesPanel } from "./LiveChangesPanel";
import { ThemeCard } from "./ThemeCard";
import { LANGUAGES } from "../../shared/i18n/consts";
import { CODES_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { statusInfo } from "../status/status";
import { BareButton, Button } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";

/** The theme cards and the follow-system switch. */
function ThemePanel() {
  const following = () => chosenTheme() === null;
  return (
    <section class={styles.panel}>
      <h2>{t(I18N_KEYS.SETTINGS_THEME_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_THEME_NOTE)}</p>
      <div class={styles.grid}>
        <For each={THEMES}>
          {(theme) => (
            <ThemeCard theme={theme} selected={activeTheme() === theme} onSelect={selectTheme} />
          )}
        </For>
      </div>
      <ToggleSwitch
        id={FOLLOW_SYSTEM_ID}
        class={styles.check}
        checked={following()}
        onChange={(on) => (on ? followSystem() : selectTheme(activeTheme()))}
      >
        <span>
          {t(I18N_KEYS.SETTINGS_THEME_FOLLOW_SYSTEM)}{" "}
          <span class={styles.muted}>{t(I18N_KEYS.SETTINGS_THEME_FOLLOW_SYSTEM_NOTE)}</span>
        </span>
      </ToggleSwitch>
    </section>
  );
}

/** The interface language choice. */
function LanguagePanel() {
  return (
    <section class={`${styles.panel} ${styles.narrow}`}>
      <h2>{t(I18N_KEYS.SETTINGS_LANGUAGE_TITLE)}</h2>
      <Select
        id={LANGUAGE_FIELD_ID}
        aria-label={t(I18N_KEYS.SETTINGS_LANGUAGE_TITLE)}
        value={currentLanguage()}
        onChange={(event) =>
          isLanguage(event.currentTarget.value) && setLanguage(event.currentTarget.value)
        }
      >
        <For each={sortedOptions(LANGUAGES, (language) => t(LANGUAGE_NAME_KEYS[language]))}>
          {(language) => (
            <option value={language} selected={currentLanguage() === language}>
              {t(LANGUAGE_NAME_KEYS[language])}
            </option>
          )}
        </For>
      </Select>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_STORAGE_NOTE)}</p>
    </section>
  );
}

/** The way to the list of the error codes. */
function CodesPanel() {
  return (
    <section class={`${styles.panel} ${styles.narrow}`}>
      <h2>{t(I18N_KEYS.SETTINGS_CODES_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_CODES_NOTE)}</p>
      <Button class={styles.codes} onClick={() => navigate(CODES_ROUTE.path)}>
        {t(I18N_KEYS.SETTINGS_CODES_ACTION)}
      </Button>
    </section>
  );
}

/** The read-only editor link settings. */
function EditorPanel(props: { config: UiConfig }) {
  return (
    <section class={`${styles.panel} ${styles.narrow}`}>
      <h2>{t(I18N_KEYS.SETTINGS_EDITOR_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_EDITOR_NOTE)}</p>
      <dl class={styles.facts}>
        <dt>{t(I18N_KEYS.SETTINGS_EDITOR_TEMPLATE)}</dt>
        <dd class={styles.mono}>{props.config.editor.url_template}</dd>
        <dt>{t(I18N_KEYS.SETTINGS_EDITOR_SCHEMES)}</dt>
        <dd class={styles.mono}>{props.config.editor.allowed_schemes.join(", ")}</dd>
      </dl>
    </section>
  );
}

const TAB_IDS = SETTINGS_TABS.map((tab) => tab.id);

/** The search field of the parameters, a row of its own below the tab bar; only the tab
 * "Parameters" shows it. */
function SearchRow() {
  return (
    <SearchField
      id={SETTINGS_SEARCH_ID}
      label={t(I18N_KEYS.SETTINGS_SEARCH)}
      value={effectiveSearch()}
      onInput={setEffectiveSearch}
    />
  );
}

/** The tab bar. */
function TabBar() {
  return (
    <div class={styles.bar}>
      <div
        class={styles.tabs}
        role="tablist"
        aria-label={t(I18N_KEYS.SETTINGS_TABS_LABEL)}
        onKeyDown={(event) =>
          moveAlongTabs(event, TAB_IDS, settingsTab(), showSettingsTab, SETTINGS_TAB_ID_PREFIX)
        }
      >
        <For each={SETTINGS_TABS}>
          {(tab) => (
            <BareButton
              role={TAB_ROLE}
              id={`${SETTINGS_TAB_ID_PREFIX}${tab.id}`}
              aria-controls={SETTINGS_PANEL_ID}
              aria-selected={settingsTab() === tab.id}
              tabindex={settingsTab() === tab.id ? SETTINGS_TAB_STOP.on : SETTINGS_TAB_STOP.off}
              class={cx(styles.tab, settingsTab() === tab.id && styles.on)}
              onClick={() => showSettingsTab(tab.id)}
            >
              {t(tab.label)}
            </BareButton>
          )}
        </For>
      </div>
    </div>
  );
}

/** The tab "Info": where the settings come from, and the error codes. */
function InfoPage() {
  return (
    <>
      <ConfigSourcesPanel />
      <CodesPanel />
    </>
  );
}

/** The tab "Appearance": theme, language, the start with the login, the language colours and the
 * marks of what a scan changed. */
function AppearancePage() {
  return (
    <>
      <ThemePanel />
      <LanguagePanel />
      <AutostartPanel />
      <LanguageColorsPanel />
      <LiveChangesPanel />
    </>
  );
}

/** The content of the tab that is shown. */
function TabPage() {
  return (
    <Switch>
      <Match when={settingsTab() === SETTINGS_TAB.appearance}>
        <AppearancePage />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.analysis}>
        <IndexersPanel />
        <IndexerMemoryPanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.access}>
        <CredentialsPanel />
        <Show when={uiConfig()}>{(config) => <EditorPanel config={config()} />}</Show>
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.ai}>
        <AiPanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.mcp}>
        <McpPanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.editors}>
        <EditorsPanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.effective}>
        <EffectivePanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.info}>
        <InfoPage />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.thirdParty}>
        <ThirdPartyPanel />
      </Match>
      <Match when={settingsTab() === SETTINGS_TAB.diagnosis}>
        <LogPanel />
      </Match>
    </Switch>
  );
}

/** Screen 13: the settings in ten tabs (ADR 0098, ADR 0115): appearance (theme with live preview,
 * language), analysis (layers, tools for stage 2), access (Git logins, editor link), the effective
 * settings and information (configuration file, error codes; the version is in the header) (blueprint 15.3). */
export function SettingsScreen() {
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.SETTINGS_TITLE)}</h1>
        <Show when={statusInfo()?.version}>
          {(version) => (
            <p class={styles.sub}>{t(I18N_KEYS.SETTINGS_VERSION, { version: version() })}</p>
          )}
        </Show>
      </header>
      <TabBar />
      <Show when={settingsTab() === SETTINGS_TAB.effective}>
        <SearchRow />
      </Show>
      <div
        role="tabpanel"
        id={SETTINGS_PANEL_ID}
        class={styles.page}
        aria-labelledby={`${SETTINGS_TAB_ID_PREFIX}${settingsTab()}`}
      >
        <TabPage />
      </div>
    </>
  );
}
