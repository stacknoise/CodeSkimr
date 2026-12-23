// splitter-fixed: an overlay drawer that opens over the screen, it takes no room from a neighbour
import { ESCAPE_KEY } from "../../shared/keys/consts";
import {
  createMemo,
  createSignal,
  For,
  Match,
  onCleanup,
  onMount,
  Show,
  Switch,
  type JSX,
} from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { cx } from "../../shared/ui/cx";
import { CountTab } from "../../shared/ui/CountTab";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { whileScanning } from "../projects/busy";
import { BareButton, Button } from "../../shared/ui/Button";
import { AlertItem } from "./AlertItem";
import { ReviewEntries } from "./ReviewEntries";
import { DecidedInstructions } from "./DecidedInstructions";
import { decidedInstructions } from "./decided";
import { OtherProjects } from "./OtherProjects";
import { otherProjectsWaiting, otherWaitingCount } from "./others";
import { WaitingInstructions } from "./WaitingInstructions";
import { waitingInstructionCount } from "./waiting";
import {
  BELL_ID,
  CLOSE_MARK,
  DRAWER_ID,
  LOADING,
  PANEL_ID,
  TAB_ID_PREFIX,
  TAB_KINDS,
  TAB_NAME,
  TAB_STOP,
  TABS,
  TAB,
  type TabId,
} from "./consts";
import {
  actionFailed,
  actionFailureCode,
  loadFailureCode,
  activeTab,
  alertsLoading,
  alertsOfTab,
  dismissKinds,
  doneAlerts,
  drawerShown,
  hideDrawer,
  openAlertCount,
  openAlerts,
  selectTab,
} from "./store";
import styles from "./Drawer.module.css";

/** The alerts of a tab. */
const tabAlerts = (id: TabId) => alertsOfTab(id, openAlerts(), doneAlerts());

/** Whether the tab "Open" shows the line of the instructions that wait for approval. */
const showsWaiting = () =>
  activeTab() === TAB.open && waitingInstructionCount() + otherWaitingCount() > 0;

/** Whether the tab "Dismissed" shows decisions on instructions. */
const showsDecided = (project: number | null) =>
  activeTab() === TAB.done && decidedInstructions(project).length > 0;

/** The number of a tab: its alerts and the lines of instructions it shows. */
const tabCount = (id: TabId) =>
  tabAlerts(id).length +
  (id === TAB.open ? waitingInstructionCount() + otherProjectsWaiting().length : 0) +
  (id === TAB.done ? decidedInstructions(activeProject()).length : 0);

/** One tab of the drawer, with the number of its alerts. */
function TabButton(props: { id: TabId }) {
  return (
    <CountTab
      id={`${TAB_ID_PREFIX}${props.id}`}
      panel={PANEL_ID}
      name={t(TAB_NAME[props.id])}
      count={tabCount(props.id)}
      on={activeTab() === props.id}
      classes={styles}
      onSelect={() => selectTab(props.id)}
    />
  );
}

/** The arrows move between the tabs (the pattern of a tab list). */
function onTabKey(event: KeyboardEvent): void {
  moveAlongTabs(event, TABS, activeTab(), selectTab, TAB_ID_PREFIX);
}

/** A button of the drawer that writes to the project: off while a scan of it runs. */
function ScanButton(props: { project: number; onClick: () => void; children: JSX.Element }) {
  return (
    <Button small {...whileScanning(() => props.project)} onClick={props.onClick}>
      {props.children}
    </Button>
  );
}

/** The button that dismisses every alert of the tab, after a question: a bulk dismissal is not
 * done by a single click. */
function DismissAll(props: { project: number }) {
  const [asking, setAsking] = createSignal(false);
  const count = () => tabAlerts(activeTab()).length;
  const run = () => {
    setAsking(false);
    void dismissKinds(props.project, TAB_KINDS[activeTab()]);
  };
  return (
    <Show when={activeTab() !== TAB.done && count() > 0}>
      <Show
        when={asking()}
        fallback={
          <ScanButton project={props.project} onClick={() => setAsking(true)}>
            {t(I18N_KEYS.ALERTS_DISMISS_ALL)}
          </ScanButton>
        }
      >
        <span
          class={styles.ask}
          role="group"
          aria-label={t(I18N_KEYS.ALERTS_DISMISS_ALL_ASK, { count: count() })}
        >
          <span>{t(I18N_KEYS.ALERTS_DISMISS_ALL_ASK, { count: count() })}</span>
          <ScanButton project={props.project} onClick={run}>
            {t(I18N_KEYS.ALERTS_DISMISS_ALL_YES)}
          </ScanButton>
          <Button small onClick={() => setAsking(false)}>
            {t(I18N_KEYS.ANNOTATIONS_CANCEL)}
          </Button>
        </span>
      </Show>
    </Show>
  );
}

/** The alerts of the shown tab, or what is going on instead. */
function List(props: { project: number }) {
  const items = createMemo(() => tabAlerts(activeTab()));
  return (
    <Switch>
      <Match when={alertsLoading() === LOADING.failed}>
        <div class={styles.note}>
          <ErrorNote message={t(I18N_KEYS.ALERTS_FAILED)} code={loadFailureCode()} />
        </div>
      </Match>
      <Match when={alertsLoading() === LOADING.loading}>
        <p class={styles.note}>{t(I18N_KEYS.ALERTS_LOADING)}</p>
      </Match>
      <Match when={items().length === 0 && !showsWaiting() && !showsDecided(props.project)}>
        <p class={styles.note}>{t(I18N_KEYS.ALERTS_EMPTY)}</p>
      </Match>
      <Match when={true}>
        <ul class={styles.list}>
          <Show when={showsWaiting()}>
            <WaitingInstructions />
            <OtherProjects />
          </Show>
          <Show when={showsDecided(props.project)}>
            <DecidedInstructions project={props.project} />
          </Show>
          <For each={items()}>{(alert) => <AlertItem project={props.project} alert={alert} />}</For>
        </ul>
      </Match>
    </Switch>
  );
}

/** The head of the drawer: the title, the number of open alerts, "dismiss all" and the cross. */
function Head(props: { project: number }) {
  return (
    <header class={styles.head}>
      <b class={styles.title}>{t(I18N_KEYS.ALERTS_TITLE)}</b>
      <span class={styles.chip}>
        {t(I18N_KEYS.ALERTS_OPEN_CHIP, {
          count: (openAlertCount() ?? 0) + waitingInstructionCount(),
        })}
      </span>
      <span class={styles.fill} />
      <DismissAll project={props.project} />
      <BareButton class={styles.x} aria-label={t(I18N_KEYS.ALERTS_CLOSE)} onClick={hideDrawer}>
        {CLOSE_MARK}
      </BareButton>
    </header>
  );
}

/** The tab list of the drawer. */
function Tabs() {
  return (
    <div
      class={styles.tabs}
      role="tablist"
      aria-label={t(I18N_KEYS.ALERTS_TABS_LABEL)}
      onKeyDown={onTabKey}
    >
      <For each={TABS}>{(id) => <TabButton id={id} />}</For>
    </div>
  );
}

/** The panel with the head, the tabs and the list. Focus moves into it when it opens, and back to
 * the bell when it closes; Escape closes it. */
function Panel(props: { project: number }) {
  let root: HTMLElement | undefined;
  onMount(() => root?.focus());
  onCleanup(() => document.getElementById(BELL_ID)?.focus());
  return (
    <aside
      id={DRAWER_ID}
      ref={(element) => (root = element)}
      class={styles.drawer}
      role="dialog"
      aria-label={t(I18N_KEYS.ALERTS_TITLE)}
      tabIndex={TAB_STOP.skipped}
      onKeyDown={(event) => event.key === ESCAPE_KEY && hideDrawer()}
    >
      <Head project={props.project} />
      <Show when={actionFailed()}>
        <div class={styles.note}>
          <ErrorNote message={t(I18N_KEYS.ALERTS_ACTION_FAILED)} code={actionFailureCode()} />
        </div>
      </Show>
      <ReviewEntries project={props.project} />
      <Tabs />
      <div
        id={PANEL_ID}
        role="tabpanel"
        class={styles.body}
        aria-labelledby={`${TAB_ID_PREFIX}${activeTab()}`}
      >
        <List project={props.project} />
        <p class={styles.baseline}>{t(I18N_KEYS.ALERTS_BASELINE)}</p>
      </div>
      <p class={styles.footer}>{t(I18N_KEYS.ALERTS_FOOTER)}</p>
    </aside>
  );
}

/** The drawer of the alerts (mock 15, `Alerts.dc.html`): it slides in from the right over a dimmed
 * screen. A click on the dimmed part closes it. */
export function AlertsDrawer() {
  return (
    <Show when={drawerShown() ? activeProject() : null}>
      {(project) => (
        <>
          <div class={styles.dim} onClick={hideDrawer} aria-hidden={true} />
          <Panel project={project()} />
        </>
      )}
    </Show>
  );
}
