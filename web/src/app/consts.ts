import { I18N_KEYS } from "../shared/i18n/keys";
import type { MessageKey } from "../shared/i18n/i18n";
import type { ErrorCode } from "../shared/api/error-codes.generated";
import type { IconName } from "../shared/ui/Icon";

/** Id of the element the UI is drawn into. */
export const ROOT_ID = "root";

/** Id of the loading page in `index.html`; the app removes it as soon as it starts. */
export const BOOT_ID = "boot";

/** The screens of the rail, top to bottom; the settings sit at the bottom (mock 13). */
export interface Route {
  path: string;
  label: MessageKey;
  icon: IconName;
  /** The screen shows the data of a project, so it stays shut until one is open. */
  needsProject?: boolean;
  /** The screen also works for a main project, which holds no data of its own (ADR 0256); every
   * other screen that needs a project stays shut while a main project is open. */
  worksForMain?: boolean;
  /** What a scan of the open project does to the button (see `railLock.ts`): `any` shuts it
   * while any scan of the project runs, `first` only while the project has no finished scan yet.
   * Without it the screen stays usable during a scan. */
  scanLock?: ScanLock;
}

/** How a screen of the rail depends on a scan of the open project. */
export type ScanLock = "any" | "first";

export const PROJECTS_ROUTE: Route = { path: "/", label: I18N_KEYS.NAV_PROJECTS, icon: "projects" };
export const EXPLORER_ROUTE: Route = {
  path: "/explorer",
  label: I18N_KEYS.NAV_EXPLORER,
  icon: "explorer",
  needsProject: true,
  scanLock: "first",
};
/** Screen 6; it is reached from the explorer and the graph, so it has no button in the rail. */
export const USAGES_ROUTE = { path: "/usages", label: I18N_KEYS.USAGES_TITLE } as const;
/** The code of two symbols side by side (ADR 0154); it is reached from the explorer and from the
 * convention check, so it has no button in the rail. */
export const COMPARE_ROUTE = {
  path: "/compare",
  label: I18N_KEYS.SYMBOLCOMPARE_TITLE,
} as const;
/** The tickets that commit messages name (mock 127); it is reached from the history of the
 * explorer panel, so it has no button in the rail. */
export const TICKETS_ROUTE = { path: "/tickets", label: I18N_KEYS.TICKETS_TITLE } as const;
/** All commits that changed the lines of one symbol (mock 122); it is reached from the history of
 * the explorer panel, so it has no button in the rail. */
export const COMMITS_ROUTE = {
  path: "/commits",
  label: I18N_KEYS.EXPLORER_COMMITS_TITLE,
} as const;
/** The list of the error codes to look up; it is reached from the settings, so it has no button in
 * the rail. */
export const CODES_ROUTE = { path: "/codes", label: I18N_KEYS.CODES_TITLE } as const;
/** The board of the tasks and the notes of the project (mock 16). */
export const ANNOTATIONS_ROUTE: Route = {
  path: "/annotations",
  label: I18N_KEYS.NAV_ANNOTATIONS,
  icon: "annotations",
  needsProject: true,
};
/** The former scan screen; its content is the tab "Scan" of the projects screen now, and the old
 * address leads there (ADR 0096). */
export const LEGACY_SCAN_PATH = "/scan";
export const GRAPH_ROUTE: Route = {
  path: "/graph",
  label: I18N_KEYS.NAV_GRAPH,
  icon: "graph",
  needsProject: true,
  scanLock: "first",
};
/** The statistics of the project (ADR 0081). */
export const STATS_ROUTE: Route = {
  path: "/stats",
  label: I18N_KEYS.NAV_STATS,
  icon: "stats",
  needsProject: true,
  scanLock: "any",
};
/** How the layer violations, the cycles and the coupling develop from scan to scan (ADR 0219). */
export const DRIFT_ROUTE: Route = {
  path: "/drift",
  label: I18N_KEYS.NAV_DRIFT,
  icon: "drift",
  needsProject: true,
  scanLock: "any",
};
/** The shortest call path between two symbols (ADR 0217); it is reached from the explorer too. */
export const PATH_ROUTE: Route = {
  path: "/path",
  label: I18N_KEYS.NAV_PATH,
  icon: "route",
  needsProject: true,
  scanLock: "first",
};
/** What the difference between two scans of the project hits (ADR 0097). */
export const CHANGE_ROUTE: Route = {
  path: "/change",
  label: I18N_KEYS.NAV_CHANGE,
  icon: "diff",
  needsProject: true,
  scanLock: "first",
};
/** The architecture rules of the project and their violations (ADR 0104). */
export const RULES_ROUTE: Route = {
  path: "/rules",
  label: I18N_KEYS.NAV_RULES,
  icon: "rules",
  needsProject: true,
  scanLock: "first",
};
/** The bridge rules of the project and what they link over the borders of languages (ADR 0126). */
export const BRIDGES_ROUTE: Route = {
  path: "/bridges",
  label: I18N_KEYS.NAV_BRIDGES,
  icon: "bridge",
  needsProject: true,
  worksForMain: true,
  scanLock: "first",
};
/** The layers of the project: where they are set from its namespaces (ADR 0065, ADR 0112). */
export const LAYERS_ROUTE: Route = {
  path: "/layers",
  label: I18N_KEYS.NAV_LAYERS,
  icon: "layers",
  needsProject: true,
  scanLock: "first",
};
/** The check of the code rules of the project folder, as `codeskimr check` does it (ADR 0116). */
export const CONVENTIONS_ROUTE: Route = {
  path: "/conventions",
  label: I18N_KEYS.NAV_CONVENTIONS,
  icon: "conventions",
  needsProject: true,
};
/** The calls that agents made through MCP, and the switch of MCP (ADR 0131). It shows no project
 * but the whole catalog. */
export const MCP_LOG_ROUTE: Route = {
  path: "/mcp-log",
  label: I18N_KEYS.NAV_MCP_LOG,
  icon: "mcp",
};
/** Which tests reach a symbol, and which code no test reaches (ADR 0218). */
export const REACH_ROUTE: Route = {
  path: "/tests",
  label: I18N_KEYS.NAV_REACH,
  icon: "tests",
  needsProject: true,
  scanLock: "first",
};
/** The files the newest scan read with syntax errors (`PRS-103`, ADR 0122). */
export const SYNTAX_ROUTE: Route = {
  path: "/syntax-errors",
  label: I18N_KEYS.NAV_SYNTAX,
  icon: "alert",
  needsProject: true,
  scanLock: "first",
};
/** The instructions for agents of the open project: what agents and people wrote down about it
 * (ADR 0153). It needs no scan lock: it reads and writes its own tables, not scan data. */
export const INSTRUCTIONS_ROUTE: Route = {
  path: "/instructions",
  label: I18N_KEYS.NAV_INSTRUCTIONS,
  icon: "instructions",
  needsProject: true,
  worksForMain: true,
};
/** The questions "does this exist already?" of the MCP tools, for a person (issue #892). */
export const LOOKUP_ROUTE: Route = {
  path: "/exists",
  label: I18N_KEYS.NAV_LOOKUP,
  icon: "search",
  needsProject: true,
  scanLock: "first",
};
/** A pasted stack trace and its way through the code (ADR 0311, mocks 154 to 156). It reads scan
 * data, so it waits for the first scan. */
export const TRACE_ROUTE: Route = {
  path: "/trace",
  label: I18N_KEYS.NAV_TRACE,
  icon: "trace",
  needsProject: true,
  scanLock: "first",
};
/** The page of one work (ADR 0315, mock 172): opened from the list, so the button of the list stays
 * marked. The chosen work is kept in the memory of the screen. */
export const WORK_PAGE_ROUTE = { path: "/work/page", label: I18N_KEYS.NAV_WORK } as const;
/** The branches and folders an agent works on (ADR 0315, mock 171). It reads its own tables, not
 * scan data; the rail shows it only while `work.enabled` is on (`workEnabled`). */
export const WORK_ROUTE: Route = {
  path: "/work",
  label: I18N_KEYS.NAV_WORK,
  icon: "pulse",
  needsProject: true,
};
/** The places in the newest scan of the open project where the code looks like a design pattern
 * (ADR 0152). It reads scan data, so it waits for the first scan. */
export const PATTERN_PLACES_ROUTE: Route = {
  path: "/pattern-places",
  label: I18N_KEYS.NAV_PATTERN_PLACES,
  icon: "patternPlaces",
  needsProject: true,
  scanLock: "first",
};
/** The lessons that explain the common design patterns step by step (ADR 0152). It needs no
 * project. */
export const PATTERNS_ROUTE: Route = {
  path: "/patterns",
  label: I18N_KEYS.NAV_PATTERNS,
  icon: "patterns",
};
export const SETTINGS_ROUTE: Route = {
  path: "/settings",
  label: I18N_KEYS.NAV_SETTINGS,
  icon: "settings",
};

/** The button of the rail that stays marked on a screen that has no button of its own: the symbol
 * view is the symbol level of the graph. */
export const RAIL_OWNER: Record<string, string> = {
  [USAGES_ROUTE.path]: GRAPH_ROUTE.path,
  [WORK_PAGE_ROUTE.path]: WORK_ROUTE.path,
  [COMPARE_ROUTE.path]: EXPLORER_ROUTE.path,
  [TICKETS_ROUTE.path]: EXPLORER_ROUTE.path,
  [COMMITS_ROUTE.path]: EXPLORER_ROUTE.path,
};

/** Paths of the screens that show the data of a project; the usages screen has no button of its
 * own but needs a project as well. */
export const PROJECT_PATHS: readonly string[] = [
  EXPLORER_ROUTE.path,
  GRAPH_ROUTE.path,
  PATH_ROUTE.path,
  ANNOTATIONS_ROUTE.path,
  STATS_ROUTE.path,
  DRIFT_ROUTE.path,
  CHANGE_ROUTE.path,
  LAYERS_ROUTE.path,
  RULES_ROUTE.path,
  BRIDGES_ROUTE.path,
  CONVENTIONS_ROUTE.path,
  SYNTAX_ROUTE.path,
  REACH_ROUTE.path,
  LOOKUP_ROUTE.path,
  TRACE_ROUTE.path,
  WORK_ROUTE.path,
  WORK_PAGE_ROUTE.path,
  INSTRUCTIONS_ROUTE.path,
  PATTERN_PLACES_ROUTE.path,
  USAGES_ROUTE.path,
  COMPARE_ROUTE.path,
  TICKETS_ROUTE.path,
  COMMITS_ROUTE.path,
];

/** Screens in the upper part of the rail. */
export const MAIN_ROUTES: Route[] = [
  PROJECTS_ROUTE,
  EXPLORER_ROUTE,
  GRAPH_ROUTE,
  PATH_ROUTE,
  STATS_ROUTE,
  DRIFT_ROUTE,
  CHANGE_ROUTE,
  REACH_ROUTE,
  CONVENTIONS_ROUTE,
  SYNTAX_ROUTE,
  INSTRUCTIONS_ROUTE,
  ANNOTATIONS_ROUTE,
  LAYERS_ROUTE,
  RULES_ROUTE,
  BRIDGES_ROUTE,
  PATTERN_PLACES_ROUTE,
  LOOKUP_ROUTE,
  TRACE_ROUTE,
  WORK_ROUTE,
];
/** Screens in the lower part of the rail: the design patterns sit above the MCP log, which sits
 * directly above the settings. */
export const FOOTER_ROUTES: Route[] = [PATTERNS_ROUTE, MCP_LOG_ROUTE, SETTINGS_ROUTE];

/** Logo letter of the top bar. */
export const LOGO_LETTER = "C";

/** Separates the product name from the project in the top bar. */
export const BREADCRUMB_SLASH = "/";

/** Separates the parts of the chip next to the project name. */
export const CHIP_SEPARATOR = " · ";

/** Event of the browser when the user goes back or forward. */
export const POPSTATE_EVENT = "popstate";

/** Value of `aria-current` for the screen that is shown. */
export const CURRENT_PAGE = "page";

/** Marks a working connection in the status bar. */
export const STATUS_DOT = "●";

/** Screens that use the whole main area, without padding. */
export const FLUSH_PATHS: readonly string[] = [
  EXPLORER_ROUTE.path,
  GRAPH_ROUTE.path,
  PATH_ROUTE.path,
  USAGES_ROUTE.path,
  PATTERN_PLACES_ROUTE.path,
];

/** The line in the console and in the copied details that names the code. */
export const ERROR_CODE_FIELD = "code";
/** Separates the lines of the copied details of the error panel. */
export const DETAILS_LINE_BREAK = "\n";
/** The code of an exception nobody expected: it is a bug (blueprint 11.6, E-03). */
export const UNEXPECTED_CODE: ErrorCode = "UI-901";

/** The name under which the app keeps the scroll position of the main area in the entry of the history (ADR 0157). */
export const MAIN_SCROLL_NAME = "main";
