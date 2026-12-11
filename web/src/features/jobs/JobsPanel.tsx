import { ESCAPE_KEY } from "../../shared/keys/consts";
// splitter-fixed: an overlay drawer that opens over the screen, it takes no room from a neighbour
import { createEffect, createMemo, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { cx } from "../../shared/ui/cx";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { stopFailed } from "../scan/jobs";
import type { JobInfo } from "../scan/jobs";
import type { MessageKey } from "../../shared/i18n/i18n";
import {
  CLOCK_TICK_MS,
  ENDED_KEPT,
  JOBS_BODY_ID,
  JOBS_BUTTON_ID,
  JOBS_PANEL_ID,
  JOBS_TAB_PREFIX,
  TAB,
  TAB_NAME,
  TAB_STOP,
  TABS,
  type TabId,
} from "./consts";
import { JobRow } from "./JobRow";
import {
  clearEnded,
  endedJobs,
  hideJobs,
  jobsClearFailed,
  jobsShown,
  jobsTab,
  openJobs,
  runningJobs,
  selectJobsTab,
  waitingJobs,
} from "./store";
import { tickJobsClock } from "../scan/jobs";
import { CountTab } from "../../shared/ui/CountTab";
import { Button } from "../../shared/ui/Button";
import styles from "./JobsPanel.module.css";

const JOBS_OF_TAB: Record<TabId, () => JobInfo[]> = {
  running: runningJobs,
  waiting: waitingJobs,
  ended: endedJobs,
};
const EMPTY_NOTE: Record<TabId, MessageKey> = {
  running: I18N_KEYS.JOBS_EMPTY_RUNNING,
  waiting: I18N_KEYS.JOBS_EMPTY_WAITING,
  ended: I18N_KEYS.JOBS_EMPTY_ENDED,
};
const jobsOfTab = (id: TabId) => JOBS_OF_TAB[id]();

function TabButton(props: { id: TabId }) {
  return (
    <CountTab
      id={`${JOBS_TAB_PREFIX}${props.id}`}
      panel={JOBS_BODY_ID}
      name={t(TAB_NAME[props.id])}
      count={jobsOfTab(props.id).length}
      on={jobsTab() === props.id}
      classes={styles}
      onSelect={() => selectJobsTab(props.id)}
    />
  );
}

function Tabs() {
  return (
    <div
      class={styles.tabs}
      role="tablist"
      aria-label={t(I18N_KEYS.JOBS_TABS_LABEL)}
      onKeyDown={(event) => moveAlongTabs(event, TABS, jobsTab(), selectJobsTab, JOBS_TAB_PREFIX)}
    >
      <For each={TABS}>{(id) => <TabButton id={id} />}</For>
    </div>
  );
}

/** The jobs of the shown tab, or the words that there are none. */
function List() {
  const items = createMemo(() => jobsOfTab(jobsTab()));
  return (
    <Show
      when={items().length > 0}
      fallback={
        <p class={styles.note}>
          {t(EMPTY_NOTE[jobsTab()])}
        </p>
      }
    >
      <ul class={styles.list}>
        <For each={items()}>{(job) => <JobRow job={job} />}</For>
      </ul>
    </Show>
  );
}

/** The foot of the panel: on "Ended" the button that clears the list, on "Running" a tip. */
function Footer() {
  return (
    <footer class={styles.footer}>
      <Switch>
        <Match when={jobsTab() === TAB.ended}>
          <Button small disabled={endedJobs().length === 0} onClick={() => void clearEnded()}>
            {t(I18N_KEYS.JOBS_CLEAR)}
          </Button>
          <span>{t(I18N_KEYS.JOBS_CLEAR_NOTE, { count: ENDED_KEPT })}</span>
        </Match>
        <Match when={true}>
          <span>{t(I18N_KEYS.JOBS_FOOTER_RUNNING)}</span>
          <span class={styles.esc}>{t(I18N_KEYS.JOBS_FOOTER_ESC)}</span>
        </Match>
      </Switch>
    </footer>
  );
}

/** While the panel is open and a job runs the elapsed times move every second; a quiet panel has
 * no timer (blueprint 16.1). */
function tickWhileRunning() {
  const running = createMemo(() => openJobs().length > 0);
  createEffect(() => {
    if (running()) {
      const timer = setInterval(tickJobsClock, CLOCK_TICK_MS);
      onCleanup(() => clearInterval(timer));
    }
  });
}

/** What went wrong with the last stop or the last clearing, if anything. */
function Notes() {
  return (
    <>
      <Show when={stopFailed()}>
        {(failure) => (
          <div class={styles.note}>
            <ErrorNote message={t(I18N_KEYS.JOBS_CANCEL_FAILED)} code={failure().code} />
          </div>
        )}
      </Show>
      <Show when={jobsClearFailed()}>
        <p class={styles.note} role="alert">
          {t(I18N_KEYS.JOBS_CLEAR_FAILED)}
        </p>
      </Show>
    </>
  );
}

/** The panel: focus moves into it when it opens and back to the button when it closes; `Esc`
 * closes it. */
function Panel() {
  tickWhileRunning();
  let root: HTMLElement | undefined;
  onMount(() => root?.focus());
  onCleanup(() => document.getElementById(JOBS_BUTTON_ID)?.focus());
  return (
    <aside
      id={JOBS_PANEL_ID}
      ref={(element) => (root = element)}
      class={styles.drawer}
      role="dialog"
      aria-label={t(I18N_KEYS.JOBS_TITLE)}
      tabIndex={TAB_STOP.skipped}
      onKeyDown={(event) => event.key === ESCAPE_KEY && hideJobs()}
    >
      <header class={styles.head}>
        <b class={styles.title}>{t(I18N_KEYS.JOBS_TITLE)}</b>
        <Button small onClick={hideJobs}>
          {t(I18N_KEYS.JOBS_CLOSE)}
        </Button>
      </header>
      <Tabs />
      <Notes />
      <div
        id={JOBS_BODY_ID}
        role="tabpanel"
        class={styles.body}
        aria-labelledby={`${JOBS_TAB_PREFIX}${jobsTab()}`}
      >
        <List />
        <p class={styles.hint}>{t(I18N_KEYS.JOBS_SCANS_HINT)}</p>
      </div>
      <Footer />
    </aside>
  );
}

/** The panel of the background processes (ADR 0123): a drawer on the right like the panel of the
 * alerts, over a dimmed screen. A click on the dimmed part closes it. */
export function JobsPanel() {
  return (
    <Show when={jobsShown()}>
      <div class={styles.dim} onClick={hideJobs} aria-hidden={true} />
      <Panel />
    </Show>
  );
}
