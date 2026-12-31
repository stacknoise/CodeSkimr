import { createEffect, ErrorBoundary, For, onCleanup, Show } from "solid-js";
import { Dynamic } from "solid-js/web";
import { AlertsDrawer } from "../features/alerts/Drawer";
import { drawerShown, hideDrawer, refreshCount } from "../features/alerts/store";
import { JobsPanel } from "../features/jobs/JobsPanel";
import { hideJobs, jobsShown } from "../features/jobs/store";
import { CodesScreen } from "../features/codes/CodesScreen";
import { BoardScreen } from "../features/annotations/BoardScreen";
import { PatternPlacesScreen } from "../features/patterns/PatternPlacesScreen";
import { PatternsScreen } from "../features/patterns/PatternsScreen";
import { ConnectionScreen } from "../features/session/ConnectionScreen";
import { GraphScreen } from "../features/graph/GraphScreen";
import { PathScreen } from "../features/path/PathScreen";
import { ExplorerScreen } from "../features/explorer/ExplorerScreen";
import { clearWaiting, refreshWaiting, watchWaiting } from "../features/alerts/waiting";
import { listenToScans } from "../features/scan/events";
import { refreshJobs } from "../features/scan/jobs";
import { DriftScreen } from "../features/drift/DriftScreen";
import { ChangeScreen } from "../features/change/ChangeScreen";
import { McpLogScreen } from "../features/mcplog/McpLogScreen";
import { ConventionsScreen } from "../features/conventions/ConventionsScreen";
import { ReachScreen } from "../features/reach/ReachScreen";
import { SyntaxErrorsScreen } from "../features/syntaxerrors/SyntaxErrorsScreen";
import { InstructionsScreen } from "../features/instructions/InstructionsScreen";
import { LookupScreen } from "../features/lookup/LookupScreen";
import { TraceScreen } from "../features/trace/TraceScreen";
import { followWorks, workEnabled } from "../features/work/store";
import { WorkPage } from "../features/work/WorkPage";
import { WorkScreen } from "../features/work/WorkScreen";
import { LayersScreen } from "../features/layers/LayersScreen";
import { BridgesScreen } from "../features/bridges/BridgesScreen";
import { RulesScreen } from "../features/rules/RulesScreen";
import { StatsScreen } from "../features/stats/StatsScreen";
import { showScan } from "../features/projects/page";
import { ProjectsScreen } from "../features/projects/ProjectsScreen";
import { QuickSearch } from "../features/search/QuickSearch";
import { useSearchShortcut } from "../features/search/keys";
import { focusSearch, openAdvancedSearch } from "../features/search/search";
import { UsagesScreen } from "../features/usages/UsagesScreen";
import { CompareScreen } from "../features/compare/CompareScreen";
import { TicketsScreen } from "../features/tickets/TicketsScreen";
import { AllCommitsScreen } from "../features/explorer/AllCommitsScreen";
import { StatusBar } from "../features/status/StatusBar";
import { SettingsScreen } from "../features/settings/SettingsScreen";
import { t } from "../shared/i18n/i18n";
import { I18N_KEYS } from "../shared/i18n/keys";
import { useEmptyText } from "../shared/table/emptyText";
import { activeProject } from "../shared/project/active";
import { KIND } from "../shared/session/consts";
import { sessionState } from "../shared/session/session";
import { cx } from "../shared/ui/cx";
import { screenAt, type ScreenTable } from "../shared/ui/screenAt";
import {
  ANNOTATIONS_ROUTE,
  CODES_ROUTE,
  COMPARE_ROUTE,
  TICKETS_ROUTE,
  COMMITS_ROUTE,
  EXPLORER_ROUTE,
  FLUSH_PATHS,
  FOOTER_ROUTES,
  GRAPH_ROUTE,
  INSTRUCTIONS_ROUTE,
  MAIN_ROUTES,
  PROJECT_PATHS,
  PROJECTS_ROUTE,
  LEGACY_SCAN_PATH,
  MAIN_SCROLL_NAME,
  CHANGE_ROUTE,
  DRIFT_ROUTE,
  LAYERS_ROUTE,
  CONVENTIONS_ROUTE,
  MCP_LOG_ROUTE,
  PATH_ROUTE,
  PATTERN_PLACES_ROUTE,
  PATTERNS_ROUTE,
  SYNTAX_ROUTE,
  REACH_ROUTE,
  LOOKUP_ROUTE,
  TRACE_ROUTE,
  WORK_PAGE_ROUTE,
  WORK_ROUTE,
  BRIDGES_ROUTE,
  RULES_ROUTE,
  SETTINGS_ROUTE,
  STATS_ROUTE,
  USAGES_ROUTE,
} from "./consts";
import styles from "./App.module.css";
import { RailLink, TopBar } from "./Frame";
import { UnexpectedError } from "./UnexpectedError";
import { ProjectCrumb } from "./ProjectCrumb";
import { currentPath, navigate } from "./router";
import { keepMainScroll } from "./mainScroll";
import { SCROLL_KEY_ATTRIBUTE } from "../shared/navigation/consts";

/** The screens of the app by their path; the projects screen answers every other path. */
const SCREENS: ScreenTable = [
  [SETTINGS_ROUTE.path, SettingsScreen],
  [CODES_ROUTE.path, CodesScreen],
  [GRAPH_ROUTE.path, GraphScreen],
  [PATH_ROUTE.path, PathScreen],
  [STATS_ROUTE.path, StatsScreen],
  [DRIFT_ROUTE.path, DriftScreen],
  [CHANGE_ROUTE.path, ChangeScreen],
  [LAYERS_ROUTE.path, LayersScreen],
  [RULES_ROUTE.path, RulesScreen],
  [BRIDGES_ROUTE.path, BridgesScreen],
  [CONVENTIONS_ROUTE.path, ConventionsScreen],
  [MCP_LOG_ROUTE.path, McpLogScreen],
  [SYNTAX_ROUTE.path, SyntaxErrorsScreen],
  [REACH_ROUTE.path, ReachScreen],
  [LOOKUP_ROUTE.path, LookupScreen],
  [TRACE_ROUTE.path, TraceScreen],
  [WORK_ROUTE.path, WorkScreen],
  [WORK_PAGE_ROUTE.path, WorkPage],
  [EXPLORER_ROUTE.path, ExplorerScreen],
  [ANNOTATIONS_ROUTE.path, BoardScreen],
  [INSTRUCTIONS_ROUTE.path, InstructionsScreen],
  [PATTERNS_ROUTE.path, PatternsScreen],
  [PATTERN_PLACES_ROUTE.path, PatternPlacesScreen],
  [USAGES_ROUTE.path, UsagesScreen],
  [COMPARE_ROUTE.path, CompareScreen],
  [TICKETS_ROUTE.path, TicketsScreen],
  [COMMITS_ROUTE.path, AllCommitsScreen],
];

/** The screen of the current path. */
function Screen() {
  return <Dynamic component={screenAt(SCREENS, currentPath(), ProjectsScreen)} />;
}

/** The old address of the scan screen shows the tab "Scan" of the open project. */
function redirectLegacyScan() {
  createEffect(() => {
    if (currentPath() === LEGACY_SCAN_PATH) {
      const project = activeProject();
      if (project !== null) {
        showScan(project);
      }
      navigate(PROJECTS_ROUTE.path);
    }
  });
}

/** Sends the user to the projects when a screen of a project is shown while none is open. */
function sendBackWithoutProject() {
  createEffect(() => {
    if (PROJECT_PATHS.includes(currentPath()) && activeProject() === null) {
      navigate(PROJECTS_ROUTE.path);
    }
  });
}

/** The number on the bell follows the project; the drawer belongs to one project. */
function followProjectOnBell() {
  createEffect(() => {
    const project = activeProject();
    hideDrawer();
    if (sessionState().kind === KIND.connected) {
      void refreshCount(project);
      clearWaiting();
      void refreshWaiting(project);
    }
  });
}

/** Follows the events of scans and reads the job list while the session is connected. */
function listenWhileConnected() {
  createEffect(() => {
    if (sessionState().kind === KIND.connected) {
      onCleanup(listenToScans());
      onCleanup(watchWaiting());
      void refreshJobs();
    }
  });
}

/** The alerts and the background processes are both drawers on the right: one closes the other. */
function oneDrawerAtATime() {
  createEffect(() => {
    if (drawerShown()) {
      hideJobs();
    }
  });
  createEffect(() => {
    if (jobsShown()) {
      hideDrawer();
    }
  });
}

/** The main area with the screen of the path; it keeps its scroll position for the Back button. */
function MainArea() {
  let main: HTMLElement | undefined;
  keepMainScroll(() => main);
  return (
    <main
      ref={main}
      class={cx(styles.main, FLUSH_PATHS.includes(currentPath()) && styles.flush)}
      {...{ [SCROLL_KEY_ATTRIBUTE]: MAIN_SCROLL_NAME }}
    >
      <Show
        when={sessionState().kind === KIND.connected}
        fallback={<ConnectionScreen state={sessionState()} />}
      >
        <ErrorBoundary fallback={(error, reset) => <UnexpectedError error={error} reset={reset} />}>
          <Screen />
        </ErrorBoundary>
      </Show>
    </main>
  );
}

/** The frame of every screen: top bar, rail, main area and status bar (blueprint 15.2). */
export function App() {
  useSearchShortcut(focusSearch, openAdvancedSearch);
  useEmptyText();
  redirectLegacyScan();
  sendBackWithoutProject();
  listenWhileConnected();
  followProjectOnBell();
  oneDrawerAtATime();
  followWorks();
  return (
    <div class={styles.root}>
      <TopBar>
        <ProjectCrumb />
      </TopBar>
      <div class={styles.body}>
        <nav class={styles.rail} aria-label={t(I18N_KEYS.NAV_LABEL)}>
          <For each={MAIN_ROUTES.filter((route) => route !== WORK_ROUTE || workEnabled())}>
            {(route) => <RailLink route={route} />}
          </For>
          <div class={styles.spacer} />
          <For each={FOOTER_ROUTES}>{(route) => <RailLink route={route} />}</For>
        </nav>
        <MainArea />
      </div>
      <QuickSearch />
      <AlertsDrawer />
      <JobsPanel />
      <StatusBar />
    </div>
  );
}
