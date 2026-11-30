import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { ErrorDetails } from "../../shared/ui/ErrorDetails";
import { projects } from "../projects/projects";
import {
  bridgesData,
  bridgesFailure,
  loadBridges,
  loadSuggestions,
  resetBridges,
  showTab,
  shownTab,
} from "./bridges";
import { TAB } from "./consts";
import { closeDialog, dialogTarget, openDialog } from "./dialog";
import { LinksTable } from "./LinksTable";
import { RuleCard } from "./RuleCard";
import { RuleDialog } from "./RuleDialog";
import { Suggestions } from "./Suggestions";
import type { BridgesOut } from "./types";
import styles from "./BridgesScreen.module.css";
import { createEffect, For, on, onCleanup, Show } from "solid-js";

/** The failure of the read, with the code and its details. */
function Failure() {
  return (
    <Show when={bridgesFailure()}>
      {(failure) => (
        <div class={styles.alert} role="alert">
          {failure().code === null
            ? t(I18N_KEYS.BRIDGES_LOAD_FAILED)
            : errorText(failure().code as ErrorCode)}
          <Show when={failure().code}>
            {(code) => <ErrorDetails code={code()} message={errorText(code())} />}
          </Show>
        </div>
      )}
    </Show>
  );
}

/** The two tabs with how many rules and links they hold. */
function Tabs(props: { data: BridgesOut }) {
  const links = () => props.data.rules.reduce((sum, rule) => sum + rule.links, 0);
  const tab = (id: (typeof TAB)[keyof typeof TAB], label: string, count: number) => (
    <button
      type="button"
      role="tab"
      aria-selected={shownTab() === id}
      class={`${styles.tab} ${shownTab() === id ? styles.tabOn : ""}`}
      onClick={() => showTab(id)}
    >
      {label} <span class={styles.count}>{count}</span>
    </button>
  );
  return (
    <div class={styles.tabs} role="tablist">
      {tab(TAB.rules, t(I18N_KEYS.BRIDGES_TAB_RULES), props.data.rules.length)}
      {tab(TAB.links, t(I18N_KEYS.BRIDGES_TAB_LINKS), links())}
    </div>
  );
}

/** The rules of the answer as cards, or the note that there are none. */
function RulesTab(props: { data: BridgesOut; running: boolean }) {
  return (
    <>
      <Show
        when={props.data.rules.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.BRIDGES_NONE)}</p>}
      >
        <div class={styles.card}>
          <For each={props.data.rules}>
            {(rule, index) => <RuleCard rule={rule} index={index()} />}
          </For>
        </div>
      </Show>
      <Suggestions running={props.running} />
    </>
  );
}

/** The tab that is shown. A project that was not scanned has rules but no links. */
function Answer(props: { data: BridgesOut; running: boolean }) {
  return (
    <>
      <Show when={!props.data.scanned}>
        <p class={styles.note}>{t(I18N_KEYS.BRIDGES_NOT_SCANNED)}</p>
      </Show>
      <Tabs data={props.data} />
      <Show
        when={shownTab() === TAB.rules}
        fallback={<LinksTable rules={props.data.rules} running={props.running} />}
      >
        <RulesTab data={props.data} running={props.running} />
      </Show>
    </>
  );
}

/** The head: the title and the button that adds a rule. A Git project has no project file to
 * write the rule into, so the button is off there with that reason. */
function Header(props: { loaded: boolean; file: boolean }) {
  const reason = () => (props.loaded && !props.file ? t(I18N_KEYS.BRIDGES_GIT) : undefined);
  return (
    <header class={styles.header}>
      <div>
        <h1>{t(I18N_KEYS.BRIDGES_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.BRIDGES_SUBTITLE)}</p>
      </div>
      <button
        type="button"
        class={`${styles.button} ${styles.primary}`}
        disabled={!props.loaded || !props.file}
        title={reason()}
        onClick={() => openDialog({ index: null, draft: null, remove: false })}
      >
        {t(I18N_KEYS.BRIDGES_ADD)}
      </button>
    </header>
  );
}

/** The screen "Bridges": the rules that link symbols over the borders of languages, with what they
 * link in the newest scan, and the drafts the files of the project suggest (ADR 0126). */
export function BridgesScreen() {
  createEffect(
    on(activeProject, (id) => {
      resetBridges();
      if (id !== null) {
        void loadBridges(id).then(() => loadSuggestions(id));
      }
    }),
  );
  onCleanup(() => {
    resetBridges();
    closeDialog();
  });
  const running = () => projects().find((row) => row.id === activeProject())?.running === true;
  return (
    <>
      <Header loaded={bridgesData() !== null} file={bridgesData()?.file_version !== undefined} />
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.BRIDGES_NO_PROJECT)}</p>}
      >
        <Failure />
        <Show when={bridgesData()}>{(data) => <Answer data={data()} running={running()} />}</Show>
        <Show when={dialogTarget()}>
          {(target) => <RuleDialog project={activeProject() as number} target={target()} />}
        </Show>
      </Show>
    </>
  );
}
