import type { ScanReport } from "../../shared/project/report";
import type { DB_STATE, SCAN_MODE, SOURCE_KIND, TOOL_STATE } from "./consts";

/** The newest scan of a project. */
export interface ScanInfo {
  snapshot: number;
  /** Seconds since the Unix epoch. */
  created: number;
  mode: (typeof SCAN_MODE)[keyof typeof SCAN_MODE];
  files: number;
  symbols: number;
  references: number;
}

/** A language of a project. */
export interface LanguageInfo {
  language: string;
  files: number;
  loc: number;
  symbols: number;
  /** Microseconds the last full scan spent parsing the language; `null` if not recorded. */
  parse_micros: number | null;
  /** Tier of the language pack; `null` if no pack of that id is installed. */
  tier: "full" | "basic" | null;
}

/** One tool that level 2 needs, and the languages of the project that need it. */
export interface ToolInfo {
  tool: string;
  role: "indexer" | "toolchain";
  state: (typeof TOOL_STATE)[keyof typeof TOOL_STATE];
  languages: string[];
  found: string | null;
  required: string | null;
  /** Where the tool was found; only the listing of the settings knows it. */
  path?: string | null;
  /** Message keys in the Fluent files of `locales/`, named by the language pack. */
  purpose_key: string;
  install_key: string;
}

/** What the check of the tools found: the output of `projects.tools`. */
export interface ToolsInfo {
  /** Seconds since the Unix epoch; `null` if nothing was checked. */
  checked_at: number | null;
  languages: { language: string; level2_ready: boolean }[];
  tools: ToolInfo[];
}

/** The file that holds the data of a project (ADR 0095). */
export interface ProjectDatabase {
  /** Absolute path of the project's database file. */
  path: string;
  /** Size of the file with its write-ahead log, in bytes; 0 if it is missing. */
  size_bytes: number;
  state: (typeof DB_STATE)[keyof typeof DB_STATE];
}

/** One table or index of the project file as `projects.database_sizes` sends it. */
export interface DatabaseSpace {
  name: string;
  /** `table` or `index`. */
  kind: string;
  /** The table an index belongs to. */
  table: string;
  bytes: number;
  /** Bytes of its pages that hold no data. */
  unused_bytes: number;
  /** About its rows or entries; the interior pages of the tree count too. */
  cells: number;
}

/** The answer of `projects.database_sizes`. */
export interface DatabaseSizesAnswer {
  page_bytes: number;
  free_bytes: number;
  used_bytes: number;
  /** The one with the most bytes first. */
  entries: DatabaseSpace[];
}

/** A file the newest scan left out because it alone could not be analysed (ADR 0085). */
export interface LeftOutFile {
  path: string;
  /** The registered code, for example `PRS-101`. */
  code: string;
  /** Whether the file is shown as the previous scan saw it; otherwise it is missing. */
  kept: boolean;
}

/** One place of the program on the machine that runs it. */
export interface ProjectPlace {
  path: string;
  /** Whether the folder is there now. */
  present: boolean;
}

/** The clone and the local project file of a Git project. */
export interface ProjectPlaces {
  clone: ProjectPlace;
  project_file: ProjectPlace;
}

/** One row of `projects.list`. */
export interface ProjectRow {
  id: number;
  name: string;
  kind: (typeof SOURCE_KIND)[keyof typeof SOURCE_KIND];
  location: string;
  branch: string | null;
  /** The name of the stored login that a Git project uses; `null` for none and for a folder
   * project, absent in an export. */
  credential?: string | null;
  commit: string | null;
  scan: ScanInfo | null;
  types: number;
  loc: number;
  languages: LanguageInfo[];
  running: boolean;
  /** Where the running scan runs: `browser` (this program), or `terminal`, `watch` or `mcp` for a
   * scan of another program that the job register names (ADR 0120); `null` if none runs. */
  running_in?: string | null;
  /** Where the data of the project lies and how large it is (ADR 0095); absent in an export. */
  database?: ProjectDatabase | null;
  /** The scan that the project needs: `full_scan` when the names of the newest scan come from
   * other naming rules than this program has, so only a full scan brings the layers and rules
   * back in line; `null` if none is due, absent in an export. */
  scan_advice?: "full_scan" | null;
  /** The project is being removed: its data goes in many short steps. */
  removing?: boolean;
  /** The removal stopped before it was done; asking for it again goes on. */
  interrupted?: boolean;
  /** The name of the project file that the repository of a Git project holds and CodeSkimr ignores
   * (ADR 0255), `null` if there is none; absent in an export. */
  ignored_repo_file?: "adoptable" | "local_exists" | null;
  /** Where a Git project keeps its clone and its local project file on this machine (ADR 0255);
   * `null` for a folder project, absent in an export. */
  local_places?: ProjectPlaces | null;
  /** The warnings of the newest scan, one per code; absent in an export. */
  warnings?: { code: string; count: number }[];
  /** The files the newest scan left out, as far as it names them; absent in an export. */
  left_out?: LeftOutFile[];
  /** How many more files it left out than `left_out` names. */
  left_out_more?: number;
  /** The last check of the tools, `null` if the project was never checked (absent in an export,
   * which does not run on the machine of the reader). */
  tools?: ToolsInfo | null;
  /** What the last scan was and what level 2 did (ADR 0072); `null` while no scan stored a report,
   * absent in an export. */
  report?: ScanReport | null;
}

/** Whether a scan from the browser started stage 2 (ADR 0072, decision 4). */
export interface Level2Start {
  state: "started" | "not_started" | "not_requested";
  /** Why it did not start: `not_permitted`, `not_confirmed`, `busy` or `paused`. */
  reason?: string | null;
}

/** The output of `projects.add` and `projects.rescan`. */
export interface Scanned {
  project: number;
  snapshot: number;
  files: number;
  symbols: number;
  references: number;
  seconds: number;
  tools: ToolsInfo;
  level2?: Level2Start;
}

/** The state of the level 2 switch of a project (`level2.status`, ADR 0071, decision 3). */
export interface Level2Status {
  state: "on" | "off" | "not_enabled" | "locked" | "no_language";
  /** Whether a confirmation exists; only informative if the state is `not_enabled`. */
  confirmed: boolean;
  /** `window` if the server can open the console window, `copy` if the screen shows the command. */
  launch: "window" | "copy";
  /** The container engine the owner chose for the project (ADR 0138); `null` if none. Shown only. */
  container_engine: "docker" | "podman" | null;
  /** The owner released a daemon that runs as root for the containers of the project. Shown only. */
  root_release: boolean;
}

/** The answer of `POST /api/v1/level2/confirm-window`. */
export interface ConfirmWindow {
  launch: "window" | "copy";
  command?: string;
}

/** The answer of `projects.compact`: the size of the file without its log before and after. */
export interface CompactAnswer {
  project: number;
  before_bytes: number;
  after_bytes: number;
}
