import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { codeText, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { LoadFailure } from "../../shared/ui/LoadFailure";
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
import { TabBar } from "../../shared/ui/TabBar";
import { PrimaryButton } from "../../shared/ui/Button";
import { hasBridgesTab, readBridgesTab, writeBridgesTab } from "./address";
import { TAB, TAB_ID_PREFIX } from "./consts";
import { closeDialog, dialogTarget, openDialog } from "./dialog";
import { Diagram } from "./Diagram";
import { LinksTable } from "./LinksTable";
import { StaleHint } from "./MainParts";
import { RuleCard } from "./RuleCard";
import { RuleDialog } from "./RuleDialog";
import { Suggestions } from "./Suggestions";
import type { BridgesOut } from "./types";
import styles from "./BridgesScreen.module.css";
import { createEffect, For, on, onCleanup, Show } from "solid-js";
import { useLiveRefresh } from "../../shared/live/refresh";

/** The tabs with how many rules and links they hold; the diagram only for a main project. */
function Tabs(props: { data: BridgesOut }) {
  const links = () => props.data.rules.reduce((sum, rule) => sum + rule.links, 0);
  const diagram = () =>
    props.data.main === true ? [{ id: TAB.diagram, label: t(I18N_KEYS.BRIDGES_TAB_DIAGRAM) }] : [];
  return (
    <TabBar
      idPrefix={TAB_ID_PREFIX}
      current={shownTab()}
      onSelect={showTab}
      tabs={[
        ...diagram(),
        { id: TAB.rules, label: t(I18N_KEYS.BRIDGES_TAB_RULES), count: props.data.rules.length },
        { id: TAB.links, label: t(I18N_KEYS.BRIDGES_TAB_LINKS), count: links() },
      ]}
    />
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
      <Show when={props.data.invalid !== undefined}>
        <p class={styles.note} role="alert">
          {codeText(props.data.invalid)} {t(I18N_KEYS.BRIDGES_INVALID)}
        </p>
      </Show>
      <Show when={props.data.scanned === false && props.data.invalid === undefined}>
        <p class={styles.note}>{t(I18N_KEYS.BRIDGES_NOT_SCANNED)}</p>
      </Show>
      <Tabs data={props.data} />
      <StaleHint data={props.data} />
      <Show when={shownTab() === TAB.diagram && props.data.main === true}>
        <Diagram data={props.data} running={props.running} />
      </Show>
      <Show when={shownTab() === TAB.rules}>
        <RulesTab data={props.data} running={props.running} />
      </Show>
      <Show when={shownTab() === TAB.links}>
        <LinksTable rules={props.data.rules} running={props.running} />
      </Show>
    </>
  );
}

/** The head: the title and the button that adds a rule. A Git project has no project file to
 * write the rule into, so the button is off there with that reason. */
function Header(props: { loaded: boolean; file: boolean; main: boolean }) {
  const reason = () => (props.loaded && !props.file ? t(I18N_KEYS.BRIDGES_GIT) : undefined);
  return (
    <header class={styles.header}>
      <div>
        <h1>{t(I18N_KEYS.BRIDGES_TITLE)}</h1>
        <p class={styles.sub}>
          {t(props.main ? I18N_KEYS.BRIDGES_SUBTITLE_MAIN : I18N_KEYS.BRIDGES_SUBTITLE)}
        </p>
      </div>
      <PrimaryButton
        disabled={!props.loaded || !props.file}
        title={reason()}
        onClick={() => openDialog({ index: null, draft: null, remove: false })}
      >
        {t(I18N_KEYS.BRIDGES_ADD)}
      </PrimaryButton>
    </header>
  );
}

/** A main project starts on its diagram unless the address names a tab or its rules could not be
 * linked (then the diagram is empty and the rules are what is to be read). */
function startOnDiagram(): void {
  const data = bridgesData();
  if (!hasBridgesTab() && data?.main === true && data.invalid === undefined) {
    showTab(TAB.diagram);
  }
}

/** Reads the rules when the project changes, and again when a scan ends while the screen is open. */
function useBridgesLoading(started: ReturnType<typeof readBridgesTab>): void {
  createEffect(
    on(activeProject, (id, before) => {
      resetBridges();
      // Only the first start takes the tab of the address; another project starts on the rules.
      if (before === undefined) showTab(started);
      if (id !== null) {
        void loadBridges(id).then(() => {
          startOnDiagram();
          return loadSuggestions(id);
        });
      }
    }),
  );
  useLiveRefresh(activeProject, (id) => loadBridges(id, true));
}

/** The screen "Bridges": the rules that link symbols over the borders of languages, with what they
 * link in the newest scan, and the drafts the files of the project suggest (ADR 0126). */
export function BridgesScreen() {
  const started = readBridgesTab();
  createEffect(() => writeBridgesTab(shownTab()));
  useBridgesLoading(started);
  onCleanup(() => {
    resetBridges();
    closeDialog();
  });
  const running = () => projects().find((row) => row.id === activeProject())?.running === true;
  return (
    <>
      <Header
        loaded={bridgesData() !== null}
        file={bridgesData()?.file_version !== undefined}
        main={bridgesData()?.main === true}
      />
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.BRIDGES_NO_PROJECT)}</p>}
      >
        <LoadFailure failure={bridgesFailure()} fallback={I18N_KEYS.BRIDGES_LOAD_FAILED} />
        <Show when={bridgesData()}>{(data) => <Answer data={data()} running={running()} />}</Show>
        <Show when={dialogTarget()}>
          {(target) => <RuleDialog project={activeProject() as number} target={target()} />}
        </Show>
      </Show>
    </>
  );
}
