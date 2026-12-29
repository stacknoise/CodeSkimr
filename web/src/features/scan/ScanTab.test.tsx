import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { currentPath, navigate } from "../../app/router";
import { enterChange, changePicked } from "../change/change";
import { openProject } from "../../shared/project/active";
import { sortRecentBy, sortSnapshotsBy } from "./order";
import { setLanguage } from "../../shared/i18n/i18n";
import { recordTime, resetTimings } from "../../shared/api/timings";
import { answer, bodyOf, callsOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { noteLevel2Progress, resetLevel2Runs } from "../projects/level2run";
import { refreshProjects } from "../projects/projects";
import { refreshStatus } from "../status/status";
import { listenToScans, resetRuns } from "./events";
import { ProjectsScreen } from "../projects/ProjectsScreen";
import { Performance } from "../status/Performance";
import { chooseProject, chooseTab, TAB_SCAN, SOURCE_LABEL } from "../../tests/pageTabs";

const ROW: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: {
    snapshot: 5,
    created: 1_800_000_000,
    mode: "full",
    files: 3812,
    symbols: 9,
    references: 4,
  },
  types: 433,
  loc: 41_208,
  languages: [
    { language: "csharp", files: 3000, loc: 38_000, symbols: 10, parse_micros: null, tier: "full" },
    { language: "xaml", files: 12, loc: 3208, symbols: 10, parse_micros: null, tier: "full" },
  ],
  running: false,
};

const RUNNING = {
  type: "scan_progressed",
  project: 1,
  stage: "analyze",
  done: 10,
  total: 100,
};

function cancelCalls(): string[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith("projects.cancel"))
    .map(([, init]) => String((init as RequestInit).body));
}

const STATUS = {
  version: "1.1.0",
  startup_ms: 180,
  memory_mb: 88,
  workers: 8,
  budgets: {
    cold_start: 300,
    search_keystroke: 10,
    explorer_switch: 16,
    usages_query: 20,
    graph_layout: 50,
    full_scan_100k_loc: 1000,
    incremental_rescan: 300,
  },
};

class FakeSocket {
  static last: FakeSocket | null = null;
  onmessage: ((message: { data: unknown }) => void) | null = null;
  onclose: (() => void) | null = null;
  constructor() {
    FakeSocket.last = this;
  }
  close() {}
  send(event: object) {
    this.onmessage?.({ data: JSON.stringify(event) });
  }
}

/** The list of the last scans (ADR 0097): the newest took 2.4 s and changed 37 files, the oldest
 * was stored before the duration was kept. */
const HISTORY = {
  average_ms: 2100,
  scans: [
    {
      snapshot: 5,
      scan: 6,
      created: 1_800_000_500,
      commit: null,
      branch: null,
      tag: null,
      mode: "incremental",
      files: 1842,
      symbols: 9,
      duration_ms: 300,
      files_changed: 0,
      program_version: "1.1.0",
      origin: "mcp",
      steps: [],
      wrote: false,
    },
    {
      snapshot: 5,
      scan: 5,
      created: 1_800_000_000,
      commit: null,
      mode: "full",
      files: 1842,
      symbols: 9,
      duration_ms: 2400,
      files_changed: 37,
      program_version: "1.1.0",
      origin: "terminal",
      steps: [
        { step: "references", duration_ms: 400 },
        { step: "reference_indexes", duration_ms: 1500 },
        { step: "commit", duration_ms: 100 },
      ],
      wrote: true,
    },
    {
      snapshot: 4,
      scan: 4,
      created: 1_799_990_000,
      commit: null,
      mode: "incremental",
      files: 1842,
      symbols: 9,
      duration_ms: 600,
      files_changed: 4,
      program_version: "1.1.0",
      origin: "terminal",
      steps: [],
      wrote: true,
    },
    {
      snapshot: 3,
      scan: 3,
      created: 1_799_900_000,
      commit: null,
      branch: null,
      tag: null,
      mode: "full",
      files: 1801,
      symbols: 9,
      duration_ms: null,
      files_changed: null,
      program_version: "1.0.0",
      origin: "terminal",
      steps: [],
      wrote: true,
    },
  ],
};

/** The kept snapshots (ADR 0155): the newest was written by scan 5 and confirmed by scan 6. */
const SNAPSHOTS = {
  schema: 1,
  snapshots: [
    {
      snapshot: 5,
      scan: 5,
      created: 1_800_000_000,
      commit: "0123456789abcdef",
      branch: "main",
      tag: "v1.0",
      mode: "full",
      files: 1842,
      symbols: 9,
      files_changed: 37,
      duration_ms: 2400,
      program_version: "1.1.0",
      origin: "terminal",
      confirmed: 1,
      last_confirmed: 1_800_000_500,
      scans: [6, 5],
      steps: HISTORY.scans[1]?.steps ?? [],
      languages: [
        { language: "rust", files: 1800, loc: 90_000, symbols: 8 },
        { language: "python", files: 42, loc: 1200, symbols: 1 },
      ],
    },
    {
      snapshot: 4,
      scan: 4,
      created: 1_799_990_000,
      commit: null,
      mode: "incremental",
      files: 1842,
      symbols: 9,
      files_changed: 4,
      duration_ms: 600,
      program_version: "1.1.0",
      origin: "terminal",
      confirmed: 0,
      last_confirmed: null,
      scans: [4],
      steps: [],
      languages: [],
    },
    {
      snapshot: 3,
      scan: 3,
      created: 1_799_900_000,
      commit: null,
      mode: "full",
      files: 1801,
      symbols: 9,
      files_changed: null,
      duration_ms: null,
      program_version: "1.0.0",
      origin: "terminal",
      confirmed: 0,
      last_confirmed: null,
      scans: [3],
      steps: [],
      languages: [],
    },
  ],
};

useServerSession();

beforeEach(() => {
  vi.stubGlobal("WebSocket", FakeSocket);
  resetRuns();
  openProject(ROW.id);
  serve({
    "projects.list": () => answer([ROW]),
    "status.info": () => answer(STATUS),
    "scans.list": () => answer(HISTORY),
    "snapshots.list": () => answer(SNAPSHOTS),
  });
});

afterEach(() => {
  resetRuns();
  resetTimings();
});

async function shown() {
  await refreshProjects();
  await refreshStatus();
  const stop = listenToScans();
  render(() => (
    <>
      <ProjectsScreen />
      <Performance />
    </>
  ));
  await chooseProject();
  await chooseTab(TAB_SCAN);
  return stop;
}

/** Opens the list of the performance targets at the status bar. */
function openPerformance(): void {
  fireEvent.click(screen.getByRole("button", { name: /^(Performance|Leistung)/ }));
}

/** No call went out for the Esc that closed a layer; the next Esc cancels the scan. */
async function cancelsOnlyOnSecondEsc(): Promise<void> {
  expect(cancelCalls()).toEqual([]);
  fireEvent.keyDown(document, { key: "Escape" });
  await vi.waitFor(() => expect(cancelCalls()).toHaveLength(1));
}

/** The screen with a server that also answers `projects.cancel`. */
/** The tab with its list of the last scans, once the compare buttons are there. */
async function shownHistory() {
  const stop = await shown();
  const history = within(await screen.findByRole("region", { name: "Recent scans" }));
  await history.findAllByRole("button", { name: "Compare with current" });
  return { stop, history };
}

/** The tab of a project whose scan already runs when the page loads. */
async function shownRunning() {
  serve({
    "projects.list": () => answer([{ ...ROW, running: true }]),
    "status.info": () => answer(STATUS),
  });
  return shown();
}

async function shownWithCancel() {
  setLanguage("en");
  serve({
    "projects.list": () => answer([ROW]),
    "status.info": () => answer(STATUS),
    "projects.cancel": () => answer({ cancelled: true }),
  });
  return shown();
}

/** Serves the tab Scan with its lists and the given answer of `snapshots.resolve_base`. */
function baseHandlers(resolve: () => Response) {
  return {
    "projects.list": () => answer([ROW]),
    "status.info": () => answer(STATUS),
    "scans.list": () => answer(HISTORY),
    "snapshots.list": () => answer(SNAPSHOTS),
    "snapshots.resolve_base": resolve,
  };
}

function serveBase(resolve: () => Response) {
  serve(baseHandlers(resolve));
}

/** A found base: the snapshot of the scan that read the tag. */
function foundBase(snapshot: number, tag: string, commit: string | null = null) {
  return () =>
    answer({ schema: 1, snapshot, scan: snapshot, created: 1, commit, branch: null, tag });
}

/** The cells of a row of the list of the last scans, counted from the left. */
const RESULT_CELL = 4;
const VERSION_CELL = 5;
const ORIGIN_CELL = 6;

describe("the tab Scan", () => {
  it("lists the last scans with the duration of each, a dash where it was not stored and what each did", async () => {
    setLanguage("en");
    const stop = await shown();
    const recent = within(await screen.findByRole("region", { name: "Recent scans" }));
    expect(await recent.findByText("4 scans")).toBeInTheDocument();
    expect(recent.getByText("2.4 s")).toBeInTheDocument();
    expect(recent.getByText("600 ms")).toBeInTheDocument();
    expect(recent.getByText("37")).toBeInTheDocument();
    expect(recent.getAllByText("—").length).toBeGreaterThan(0);
    expect(recent.getAllByText("New snapshot 5")).toHaveLength(1);
    expect(recent.getByText("Confirmed snapshot 5")).toBeInTheDocument();
    stop();
  });

  it("calls a listed scan a confirmation when the scan that wrote its snapshot is not in the list", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([ROW]),
      "status.info": () => answer(STATUS),
      "scans.list": () => answer({ ...HISTORY, scans: HISTORY.scans.slice(0, 1) }),
      "snapshots.list": () => answer(SNAPSHOTS),
    });
    const stop = await shown();
    const recent = within(await screen.findByRole("region", { name: "Recent scans" }));
    expect(await recent.findByText("1 scan")).toBeInTheDocument();
    expect(recent.getByText("Confirmed snapshot 5")).toBeInTheDocument();
    expect(recent.queryByText("New snapshot 5")).toBeNull();
    stop();
  });

  it("sorts the list of the last scans by the head that is pressed", async () => {
    setLanguage("en");
    const stop = await shown();
    const recent = within(await screen.findByRole("region", { name: "Recent scans" }));
    await recent.findByText("4 scans");
    const results = () =>
      recent
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell").at(RESULT_CELL)?.textContent);
    expect(results()[0]).toBe("Confirmed snapshot 5");
    fireEvent.click(recent.getByRole("button", { name: "Result" }));
    expect(results()[0]).toBe("New snapshot 3");
    sortRecentBy(null);
    stop();
  });

  it("names the version and the channel of each scan", async () => {
    setLanguage("en");
    const stop = await shown();
    const recent = within(await screen.findByRole("region", { name: "Recent scans" }));
    await recent.findByText("4 scans");
    expect(recent.getByRole("button", { name: "Version" })).toBeInTheDocument();
    expect(recent.getByRole("button", { name: "Started by" })).toBeInTheDocument();
    const first = within(recent.getAllByRole("row")[1] as HTMLElement).getAllByRole("cell");
    expect(first.at(VERSION_CELL)?.textContent).toBe("1.1.0");
    expect(first.at(ORIGIN_CELL)?.textContent).toBe("by an agent (MCP)");
    stop();
  });

  it("sorts the column Kind by the words shown in German, not by the stored value", async () => {
    const stop = await shown();
    setLanguage("de");
    const recent = within(await screen.findByRole("region", { name: "Letzte Scans" }));
    await recent.findAllByRole("row");
    fireEvent.click(recent.getByRole("button", { name: "Art" }));
    const modes = () =>
      recent
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).queryByText(/^(voll|inkrementell)$/)?.textContent)
        .filter((mode) => mode !== undefined);
    expect(modes()).toEqual(["inkrementell", "inkrementell", "voll", "voll"]);
    sortRecentBy(null);
    stop();
  });

  it("lists the stored snapshots with their figures and marks the current one", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    expect(await list.findByText("3 snapshots")).toBeInTheDocument();
    expect(list.getByText("current")).toBeInTheDocument();
    expect(list.getByText("0123456")).toBeInTheDocument();
    expect(list.getByText("37")).toBeInTheDocument();
    stop();
  });

  it("folds a snapshot open to its languages, its scans and the time per step of saving", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    expect(list.queryByText("Languages of the snapshot")).toBeNull();
    const [first] = await list.findAllByRole("button", { name: "Show the steps of saving" });
    fireEvent.click(first as HTMLElement);
    expect(list.getByText("Languages of the snapshot")).toBeInTheDocument();
    expect(list.getByText("Build reference indexes")).toBeInTheDocument();
    expect(list.getByText("1.5 s")).toBeInTheDocument();
    expect(list.getByText(/Confirmed by 1 scan/)).toBeInTheDocument();
    stop();
  });

  it("marks a snapshot of another version than the running program (mock 62 a)", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const buttons = await list.findAllByRole("button", { name: "Show the steps of saving" });
    for (const button of buttons) fireEvent.click(button);
    const older = list.getByText("1.0.0");
    expect(older).toHaveAttribute(
      "title",
      "1.0.0: Made by another version than the running program (1.1.0); its results can differ.",
    );
    stop();
  });

  it("shows the branch, the commit and the tag of a snapshot, and a dash where it has none", async () => {
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    expect(await list.findByText("main")).toBeInTheDocument();
    expect(list.getByText("0123456")).toBeInTheDocument();
    expect(list.getByRole("cell", { name: "v1.0" })).toBeInTheDocument();
    expect(list.getByRole("button", { name: "Branch" })).toBeInTheDocument();
    expect(list.getByRole("button", { name: "Tag" })).toBeInTheDocument();
    stop();
  });

  it("offers 'Compare with current' on every snapshot but the current one and opens the change screen with that scan as base", async () => {
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const buttons = await list.findAllByRole("button", { name: "Compare with current" });
    expect(buttons).toHaveLength(SNAPSHOTS.snapshots.length);
    // The current snapshot has nothing newer to compare with: its button is shown but greyed out.
    expect(buttons[0]).toBeDisabled();
    expect(buttons[0]).toHaveAttribute("title", expect.stringContaining("current snapshot"));
    fireEvent.click(buttons[1] as HTMLElement);
    expect(currentPath()).toBe("/change");
    expect(enterChange()).toEqual({ base: 4, target: null });
    stop();
  });

  it("opens the change screen with the snapshot that a chosen tag stands for as the base", async () => {
    setLanguage("en");
    navigate("/");
    serveBase(foundBase(4, "v1.0"));
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const show = await list.findByRole("button", { name: "Show change" });
    expect(show).toBeDisabled();
    expect(list.getByRole("combobox", { name: "Name of the base" })).toHaveValue("");
    fireEvent.input(list.getByRole("combobox", { name: "Name of the base" }), {
      target: { value: "v1.0" },
    });
    fireEvent.click(show);
    await vi.waitFor(() => expect(currentPath()).toBe("/change"));
    expect(enterChange()).toEqual({ base: 4, target: null });
    stop();
  });

  it("offers every known name of the kind as a suggestion, also after one was typed, and takes any other name", async () => {
    setLanguage("en");
    navigate("/");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const pick = await list.findByRole("combobox", { name: "Name of the base" });
    expect(pick.tagName).toBe("INPUT");
    fireEvent.input(pick, { target: { value: "v9.9" } });
    expect(pick).toHaveValue("v9.9");
    fireEvent.focus(pick);
    fireEvent.keyDown(pick, { key: "ArrowDown" });
    expect(await list.findByRole("option", { name: "v1.0" })).toBeInTheDocument();
    stop();
  });

  it("tells that the start of a hash is found only if the clone has the commit", async () => {
    setLanguage("en");
    navigate("/");
    serveBase(() => answer({ code: "CMP-403" }, 404));
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.change(await list.findByRole("combobox", { name: "What the base names" }), {
      target: { value: "commit" },
    });
    fireEvent.input(await list.findByRole("combobox", { name: "Name of the base" }), {
      target: { value: "0123abc" },
    });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    expect(await list.findByText(/start of a hash is found only/)).toBeInTheDocument();
    stop();
  });

  it("says so when a base was never scanned, and when it is the current snapshot", async () => {
    setLanguage("en");
    navigate("/");
    serveBase(() => answer({ code: "CMP-403" }, 404));
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.input(await list.findByRole("combobox", { name: "Name of the base" }), {
      target: { value: "v1.0" },
    });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    expect(await list.findByText(/was never scanned/)).toBeInTheDocument();
    expect(list.getByRole("button", { name: "Scan the base first" })).toBeInTheDocument();
    expect(list.queryByText(/start of a hash is found only/)).toBeNull();
    expect(currentPath()).not.toBe("/change");
    serveBase(foundBase(5, "v1.0"));
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    expect(await list.findByText(/nothing changed since/)).toBeInTheDocument();
    stop();
  });

  it("scans a base that was never scanned from the notice and then opens the comparison", async () => {
    setLanguage("en");
    navigate("/");
    let scanned = false;
    serve({
      ...baseHandlers(() =>
        scanned ? foundBase(7, "v2.0", "abcdef0123456789")() : answer({ code: "CMP-403" }, 404),
      ),
      "snapshots.scan_base": () => {
        scanned = true;
        return answer({ project: 1, snapshot: 7, files: 1, symbols: 1, seconds: 1 });
      },
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.input(await list.findByRole("combobox", { name: "Name of the base" }), {
      target: { value: "v2.0" },
    });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    fireEvent.click(await list.findByRole("button", { name: "Scan the base first" }));
    expect(await list.findByText("Base v2.0 scanned, comparison ready.")).toBeInTheDocument();
    expect(list.getByText("Read was commit abcdef0.")).toBeInTheDocument();
    fireEvent.click(list.getAllByRole("button", { name: "Show change" })[1] as HTMLElement);
    await vi.waitFor(() => expect(currentPath()).toBe("/change"));
    expect(callsOf("snapshots.scan_base")).toEqual([{ project: 1, kind: "tag", name: "v2.0" }]);
    stop();
  });

  it("shows the failure of a base scan with its code and lets the user choose another state", async () => {
    setLanguage("en");
    navigate("/");
    serve({
      ...baseHandlers(() => answer({ code: "CMP-403" }, 404)),
      "snapshots.scan_base": () => answer({ code: "CMP-406" }, 429),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.input(await list.findByRole("combobox", { name: "Name of the base" }), {
      target: { value: "v2.0" },
    });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    fireEvent.click(await list.findByRole("button", { name: "Scan the base first" }));
    expect(await list.findByText("The base could not be scanned.")).toBeInTheDocument();
    expect(list.getByText("CMP-406")).toBeInTheDocument();
    expect(currentPath()).not.toBe("/change");
    stop();
  });

  it("closes the offer when the name changes, so it never names a state that was not looked up", async () => {
    setLanguage("en");
    navigate("/");
    serve(baseHandlers(() => answer({ code: "CMP-403" }, 404)));
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const field = await list.findByRole("combobox", { name: "Name of the base" });
    fireEvent.input(field, { target: { value: "v2.0" } });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    expect(await list.findByText(/state of v2.0 was never scanned/)).toBeInTheDocument();
    fireEvent.input(field, { target: { value: "v3.0" } });
    expect(list.queryByRole("button", { name: "Scan the base first" })).toBeNull();
    stop();
  });

  it("keeps the notice and the looked-up name while the base scan runs, although the field changes", async () => {
    setLanguage("en");
    navigate("/");
    let release: (reply: Response) => void = () => undefined;
    let found = false;
    serve({
      ...baseHandlers(() =>
        found ? foundBase(7, "v2.0", "abcdef0123456789")() : answer({ code: "CMP-403" }, 404),
      ),
      "snapshots.scan_base": () => answer({}),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const field = await list.findByRole("combobox", { name: "Name of the base" });
    fireEvent.input(field, { target: { value: "v2.0" } });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    const pending = new Promise<Response>((resolve) => (release = resolve));
    fetchMock.mockImplementation((path: string) => {
      const id = path.replace("/api/v1/commands/", "");
      if (id === "snapshots.scan_base") return pending;
      if (id === "snapshots.resolve_base")
        return Promise.resolve(
          found ? foundBase(7, "v2.0", "abcdef0123456789")() : answer({ code: "CMP-403" }, 404),
        );
      return Promise.resolve(
        baseHandlers(() => answer({}))[id as "projects.list"]?.() ??
          answer({ code: "API-201" }, 404),
      );
    });
    fireEvent.click(await list.findByRole("button", { name: "Scan the base first" }));
    fireEvent.input(field, { target: { value: "v3.0" } });
    expect(await list.findByRole("button", { name: "Stop" })).toBeInTheDocument();
    found = true;
    release(answer({}));
    expect(await list.findByText("Base v2.0 scanned, comparison ready.")).toBeInTheDocument();
    fireEvent.click(list.getAllByRole("button", { name: "Show change" })[1] as HTMLElement);
    await vi.waitFor(() => expect(currentPath()).toBe("/change"));
    expect(callsOf("snapshots.resolve_base").at(-1)).toMatchObject({ name: "v2.0" });
    stop();
  });

  it("marks the base scans of the list and deletes them with one button", async () => {
    setLanguage("en");
    navigate("/");
    const withBase = {
      ...SNAPSHOTS,
      snapshots: [...SNAPSHOTS.snapshots, { ...SNAPSHOTS.snapshots[0], snapshot: 3, base: true }],
    };
    serve({
      ...baseHandlers(() => answer({ code: "CMP-403" }, 404)),
      "snapshots.list": () => answer(withBase),
      "snapshots.delete_base": () => answer({ deleted: 1 }),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    expect(await list.findByText("Base")).toBeInTheDocument();
    fireEvent.click(list.getByRole("button", { name: "Delete base scans" }));
    await vi.waitFor(() => expect(callsOf("snapshots.delete_base")).toEqual([{ project: 1 }]));
    stop();
  });

  it("shows why the base scans could not be deleted from the finished notice", async () => {
    setLanguage("en");
    navigate("/");
    let found = false;
    serve({
      ...baseHandlers(() =>
        found ? foundBase(7, "v2.0", "abcdef0123456789")() : answer({ code: "CMP-403" }, 404),
      ),
      "snapshots.scan_base": () => answer({}),
      "snapshots.delete_base": () => answer({ code: "PRJ-302" }, 409),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.input(await list.findByRole("combobox", { name: "Name of the base" }), {
      target: { value: "v2.0" },
    });
    fireEvent.click(list.getByRole("button", { name: "Show change" }));
    found = true;
    fireEvent.click(await list.findByRole("button", { name: "Scan the base first" }));
    expect(await list.findByText("Base v2.0 scanned, comparison ready.")).toBeInTheDocument();
    fireEvent.click(list.getAllByRole("button", { name: "Delete base scans" })[0] as HTMLElement);
    expect(await list.findByText("The base scans could not be deleted.")).toBeInTheDocument();
    stop();
  });

  it("compares the two ticked snapshots, the older one as the base", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const compare = await list.findByRole("button", { name: "Compare selected" });
    expect(compare).toBeDisabled();
    expect(compare).toHaveAttribute(
      "title",
      "Tick at least two snapshots to compare them. The oldest is the base, all newer ones form the target.",
    );
    fireEvent.click(list.getByRole("checkbox", { name: "Select snapshot 5" }));
    fireEvent.click(list.getByRole("checkbox", { name: "Select snapshot 3" }));
    expect(compare).toBeEnabled();
    fireEvent.click(compare);
    expect(currentPath()).toBe("/change");
    expect(enterChange()).toEqual({ base: 3, target: 5 });
    expect(changePicked()).toEqual({ base: 3, target: 5 });
    stop();
  });

  it("compares three ticked snapshots: the oldest is the base, the others form the target", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const compare = await list.findByRole("button", { name: "Compare selected" });
    for (const id of [5, 3, 4]) {
      fireEvent.click(list.getByRole("checkbox", { name: `Select snapshot ${id}` }));
    }
    expect(compare).toBeEnabled();
    fireEvent.click(compare);
    expect(currentPath()).toBe("/change");
    expect(enterChange()).toEqual({ base: 3, target: 5, more: [4] });
    stop();
  });

  it("deletes the ticked snapshots after a question and never the newest one", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([ROW]),
      "status.info": () => answer(STATUS),
      "scans.list": () => answer(HISTORY),
      "snapshots.list": () => answer(SNAPSHOTS),
      "snapshots.delete": () => answer({ deleted: 1 }),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    const remove = await list.findByRole("button", { name: "Delete selected" });
    expect(remove).toBeDisabled();
    fireEvent.click(list.getByRole("checkbox", { name: "Select snapshot 5" }));
    expect(remove).toBeDisabled();
    expect(remove).toHaveAttribute(
      "title",
      "The newest snapshot cannot be deleted. Remove its tick.",
    );
    fireEvent.click(list.getByRole("checkbox", { name: "Select snapshot 5" }));
    fireEvent.click(list.getByRole("checkbox", { name: "Select snapshot 3" }));
    fireEvent.click(remove);
    const popup = within(await screen.findByRole("dialog", { name: "Delete snapshots" }));
    expect(popup.getByText(/One snapshot is deleted for good/)).toBeInTheDocument();
    expect(popup.getByRole("button", { name: "Cancel" })).toHaveFocus();
    fireEvent.click(popup.getByRole("button", { name: "Delete for good" }));
    await vi.waitFor(() =>
      expect(bodyOf("snapshots.delete")).toEqual({ project: ROW.id, snapshots: [3] }),
    );
    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    stop();
  });

  it("keeps the delete question open with the failure and forgets the failure when it is closed", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([ROW]),
      "status.info": () => answer(STATUS),
      "scans.list": () => answer(HISTORY),
      "snapshots.list": () => answer(SNAPSHOTS),
      "snapshots.delete": () => answer({ code: "STO-302" }, 409),
    });
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    fireEvent.click(await list.findByRole("checkbox", { name: "Select snapshot 3" }));
    fireEvent.click(list.getByRole("button", { name: "Delete selected" }));
    const popup = within(await screen.findByRole("dialog", { name: "Delete snapshots" }));
    fireEvent.click(popup.getByRole("button", { name: "Delete for good" }));
    expect(await popup.findByRole("alert")).toBeInTheDocument();
    fireEvent.click(popup.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.click(list.getByRole("button", { name: "Delete selected" }));
    const again = within(await screen.findByRole("dialog", { name: "Delete snapshots" }));
    expect(again.queryByRole("alert")).toBeNull();
    stop();
  });

  it("sorts the list of the snapshots by the head that is pressed and keeps the current mark", async () => {
    setLanguage("en");
    const stop = await shown();
    const list = within(await screen.findByRole("region", { name: "Stored snapshots" }));
    await list.findByText("3 snapshots");
    const marks = () =>
      list
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).queryByText("current") !== null);
    expect(marks()[0]).toBe(true);
    fireEvent.click(list.getByRole("button", { name: "Time" }));
    expect(marks().filter(Boolean)).toHaveLength(1);
    expect(marks()[0]).toBe(false);
    sortSnapshotsBy(null);
    stop();
  });

  it("shows the budgets with the measured start time and recent scans when idle", async () => {
    setLanguage("en");
    const stop = await shown();
    expect(await screen.findByText("No scan running")).toBeInTheDocument();
    openPerformance();
    expect(screen.getByText("Program start")).toBeInTheDocument();
    expect(screen.getAllByText("Target < 300 ms")).toHaveLength(2);
    expect(screen.getByText("180 ms")).toBeInTheDocument();
    stop();
  });

  it("names the files the scan left out with their code, and how many more there were", async () => {
    setLanguage("en");
    serve({
      "projects.list": () =>
        answer([
          {
            ...ROW,
            left_out: [
              { path: "src/legacy.txt", code: "PRS-101", kept: false },
              { path: "src/big.cs", code: "PRS-501", kept: true },
              { path: "src/old.txt", code: "PRS-101", kept: false },
            ],
            left_out_more: 3,
          },
        ]),
      "status.info": () => answer(STATUS),
    });
    const stop = await shown();
    expect(await screen.findByText("Files left out")).toBeInTheDocument();
    expect(screen.getByText("src/legacy.txt")).toBeInTheDocument();
    expect(screen.getAllByText("PRS-101")).toHaveLength(2);
    expect(screen.getAllByText("missing in the result")).toHaveLength(2);
    expect(screen.getByText("PRS-501")).toBeInTheDocument();
    expect(screen.getByText("shown as the previous snapshot saw it")).toBeInTheDocument();
    expect(screen.getByText("and 3 more files")).toBeInTheDocument();
    expect(
      screen.getAllByText("A source file is not valid UTF-8 or UTF-16 and was skipped."),
    ).toHaveLength(1);
    stop();
  });

  it("says that the names come with the next scan if only the count is known", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([{ ...ROW, left_out: [], left_out_more: 2 }]),
      "status.info": () => answer(STATUS),
    });
    const stop = await shown();
    expect(
      await screen.findByText("2 files were left out. Their names show after the next scan."),
    ).toBeInTheDocument();
    expect(screen.queryByText("and 2 more files")).not.toBeInTheDocument();
    stop();
  });

  it("shows no list of left-out files if the scan left none out", async () => {
    setLanguage("en");
    const stop = await shown();
    expect(await screen.findByText("No scan running")).toBeInTheDocument();
    expect(screen.queryByText("Files left out")).not.toBeInTheDocument();
    stop();
  });

  it("shows the place of the scan", async () => {
    setLanguage("en");
    serve({
      "projects.list": () =>
        answer([
          {
            ...ROW,
            branch: "main",
            commit: "e07c4a1b9d",
            languages: [
              {
                language: "csharp",
                files: 3000,
                loc: 38_000,
                symbols: 9120,
                parse_micros: 620_000,
                tier: "full",
              },
              {
                language: "go",
                files: 12,
                loc: 3208,
                symbols: 212,
                parse_micros: null,
                tier: "basic",
              },
              { language: "xaml", files: 4, loc: 80, symbols: 0, parse_micros: null, tier: null },
            ],
          },
        ]),
      "status.info": () => answer(STATUS),
    });
    const stop = await shown();
    expect(await screen.findByText("shop · main @ e07c4a1 · full")).toBeInTheDocument();
    stop();
  });

  it("shows the times this session measured and a dash for the rest", async () => {
    setLanguage("en");
    recordTime("search_keystroke", 4.2);
    recordTime("graph_layout", 61);
    const stop = await shown();
    await screen.findByText("No scan running");
    openPerformance();
    expect(screen.getByText("4 ms")).toBeInTheDocument();
    expect(screen.getByText("61 ms")).toBeInTheDocument();
    expect(screen.getAllByText("—").length).toBeGreaterThanOrEqual(2);
    stop();
  });

  it("shows the cores in use while a scan runs and none once it is over", async () => {
    setLanguage("en");
    const stop = await shown();
    await screen.findByText("No scan running");
    FakeSocket.last?.send(RUNNING);
    const label = await screen.findByText("Cores active");
    expect(label.previousElementSibling?.textContent).toBe("8");
    FakeSocket.last?.send({ type: "snapshot_created", project: 1, snapshot: 6 });
    await screen.findByText("Scan finished");
    expect(label.previousElementSibling?.textContent).toBe("0");
    stop();
  });

  it.each([
    ["browser", "Stage 1 finished · stage 2 running"],
    ["terminal", /^Scan running · /],
  ])("names the title of a finished stage 1 by where the scan runs (%s)", async (origin, title) => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([{ ...ROW, running: true, running_in: origin }]),
      "status.info": () => answer(STATUS),
      "scans.list": () => answer(HISTORY),
    });
    const stop = await shown();
    if (origin === "browser") {
      noteLevel2Progress(1, { language: "typescript", stage: "level2_running" });
    }
    FakeSocket.last?.send(RUNNING);
    FakeSocket.last?.send({ type: "snapshot_created", project: 1, snapshot: 6 });
    expect(await screen.findByText(title)).toBeInTheDocument();
    resetLevel2Runs();
    stop();
  });

  it("shows no more cores than there are files to analyse", async () => {
    setLanguage("en");
    const stop = await shown();
    await screen.findByText("No scan running");
    FakeSocket.last?.send({ ...RUNNING, done: 1, total: 3 });
    const label = await screen.findByText("Cores active");
    expect(label.previousElementSibling?.textContent).toBe("3");
    stop();
  });

  it("leaves a running scan alone when Esc is pressed in a field or was already used", async () => {
    const stop = await shownWithCancel();
    FakeSocket.last?.send(RUNNING);
    await screen.findByRole("button", { name: /Cancel/ });
    const field = document.body.appendChild(document.createElement("input"));
    fireEvent.keyDown(field, { key: "Escape" });
    const used = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    used.preventDefault();
    document.dispatchEvent(used);
    expect(cancelCalls()).toEqual([]);
    field.remove();
    stop();
  });

  it("leaves a scan of another program alone when Esc is pressed", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([{ ...ROW, running: true, running_in: "terminal" }]),
      "status.info": () => answer(STATUS),
      "projects.cancel": () => answer({ cancelled: true }),
    });
    const stop = await shown();
    FakeSocket.last?.send(RUNNING);
    await screen.findByText("Cores active");
    fireEvent.keyDown(document, { key: "Escape" });
    await Promise.resolve();
    expect(cancelCalls()).toEqual([]);
    stop();
  });

  it("lets Esc close the performance window first and leaves the running scan alone", async () => {
    const stop = await shownWithCancel();
    FakeSocket.last?.send(RUNNING);
    await screen.findByRole("button", { name: /Cancel/ });
    openPerformance();
    expect(screen.getByRole("button", { name: /^Performance/ })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.getByRole("button", { name: /^Performance/ })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    await cancelsOnlyOnSecondEsc();
    stop();
  });

  it("lets Esc close the form New project first and leaves the running scan alone", async () => {
    const stop = await shownWithCancel();
    FakeSocket.last?.send(RUNNING);
    await screen.findByRole("button", { name: /Cancel/ });
    fireEvent.click(screen.getByRole("button", { name: "New" }));
    expect(screen.getByLabelText(SOURCE_LABEL)).toBeInTheDocument();
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByLabelText(SOURCE_LABEL)).toBeNull();
    await cancelsOnlyOnSecondEsc();
    stop();
  });

  it("warns when the file of the project is larger than the warning limit", async () => {
    setLanguage("en");
    const MB = 1024 * 1024;
    serve({
      "projects.list": () =>
        answer([{ ...ROW, database: { path: "/data/1.db", size_bytes: 3 * MB, state: "ok" } }]),
      "status.info": () => answer(STATUS),
      "retention.get": () =>
        answer({
          project: 1,
          recent: 5,
          recent_own: false,
          recent_default: 5,
          recent_max: 50,
          warn_size_mb: 2,
        }),
    });
    const stop = await shown();
    expect(await screen.findByText(/larger than the warning limit of 2/)).toBeInTheDocument();
    stop();
  });

  it("puts the numbers into the dialog of the button Settings and no warning about deletion on the page", async () => {
    setLanguage("en");
    serve({
      "projects.list": () => answer([ROW]),
      "status.info": () => answer(STATUS),
      "retention.get": () =>
        answer({
          project: 1,
          recent: 5,
          recent_own: false,
          recent_default: 5,
          recent_max: 50,
          warn_size_mb: 2048,
        }),
    });
    const stop = await shown();
    expect(screen.queryByText(/older snapshots? (is|are) deleted/)).toBeNull();
    expect(
      screen.queryByRole("group", { name: "Keep this many last scans in the list" }),
    ).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    const dialog = within(await screen.findByRole("dialog"));
    expect(
      await dialog.findByRole("group", { name: "Keep this many last scans in the list" }),
    ).toBeInTheDocument();
    expect(dialog.queryByRole("group", { name: "Keep this many snapshots" })).toBeNull();
    fireEvent.keyDown(document, { key: "Escape" });
    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    stop();
  });

  it("switches the button Settings off while a scan runs and says why", async () => {
    setLanguage("en");
    const stop = await shownRunning();
    const button = (await screen.findByRole("button", { name: "Settings" })) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.title).toBe("Not possible while a scan is running.");
    stop();
  });

  it("cancels the running scan with the button and with Esc", async () => {
    const stop = await shownWithCancel();
    expect(screen.queryByRole("button", { name: /Cancel/ })).toBeNull();
    FakeSocket.last?.send(RUNNING);
    fireEvent.click(await screen.findByRole("button", { name: /Cancel/ }));
    fireEvent.keyDown(document, { key: "Escape" });
    await vi.waitFor(() => expect(cancelCalls()).toHaveLength(2));
    expect(cancelCalls()[0]).toBe('{"project":1}');
    FakeSocket.last?.send({ type: "scan_stopped", project: 1, reason: "cancelled", code: null });
    expect(await screen.findByText("Scan cancelled")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Cancel/ })).toBeNull();
    stop();
  });

  it("shows the full scan time of a small project without a good or bad colour", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({
      type: "scan_progressed",
      project: 1,
      stage: "analyze",
      done: 1,
      total: 2,
    });
    FakeSocket.last?.send({ type: "snapshot_created", project: 1, snapshot: 6 });
    await screen.findByText("Scan finished");
    openPerformance();
    const row = screen.getByText("Scan 100k lines").parentElement as HTMLElement;
    const value = row.lastElementChild as HTMLElement;
    expect(value.className).not.toMatch(/good|bad/);
    stop();
  });

  it("leaves the time of loading language packs out of the measured scan time", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({ ...RUNNING, stage: "fetch", done: 1, total: 1 });
    FakeSocket.last?.send({
      type: "snapshot_created",
      project: 1,
      snapshot: 6,
      pack_load_ms: 60_000,
    });
    await screen.findByText("Scan finished");
    openPerformance();
    const row = screen.getByText("Scan 100k lines").parentElement as HTMLElement;
    // The load took longer than the whole run in the browser, so nothing is left to measure.
    expect(within(row).getByText("0 ms")).toBeInTheDocument();
    stop();
  });

  it("follows a scan over the stream, stage by stage", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({
      type: "scan_progressed",
      project: 1,
      stage: "fetch",
      done: 1,
      total: 1,
    });
    FakeSocket.last?.send({
      type: "scan_progressed",
      project: 1,
      stage: "analyze",
      done: 2364,
      total: 3812,
    });
    expect(await screen.findByText("Scan running")).toBeInTheDocument();
    // Once in the card of the scan and once on the row of the stage.
    expect(screen.getAllByText("62 %")).toHaveLength(2);
    expect(screen.getByRole("progressbar", { name: "Progress of the scan" })).toHaveAttribute(
      "aria-valuenow",
      "62",
    );
    expect(screen.getByText("2,364 of 3,812 files", { exact: false })).toBeInTheDocument();
    const pipeline = screen.getByRole("group", { name: "Pipeline" });
    expect(within(pipeline).getByText("Fetch source")).toBeInTheDocument();
    expect(
      within(pipeline).getByText(/Tree-sitter, in parallel · 2,364 \/ 3,812/),
    ).toBeInTheDocument();
    FakeSocket.last?.send({ type: "snapshot_created", project: 1, snapshot: 6 });
    expect(await screen.findByText("Scan finished")).toBeInTheDocument();
    expect(screen.getAllByText("100 %")[0]).toBeInTheDocument();
    stop();
  });

  it("calls the scan of a project that was never scanned the first one", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, scan: null }]),
      "status.info": () => answer(STATUS),
    });
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send(RUNNING);
    await screen.findByText("Scan running");
    expect(document.body).toHaveTextContent("shop · full (first scan)");
    stop();
  });

  it("calls the running scan of a project that was scanned before incremental", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send(RUNNING);
    await screen.findByText("Scan running");
    expect(document.body).toHaveTextContent("shop · incremental");
    expect(screen.queryByText(/first scan/)).toBeNull();
    stop();
  });

  it("shows a share only for a stage that counts, and a moving bar for one that cannot", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({ ...RUNNING, stage: "fetch", done: 1, total: 1 });
    FakeSocket.last?.send({ ...RUNNING, stage: "analyze", done: 100, total: 100 });
    FakeSocket.last?.send({ ...RUNNING, stage: "resolve", done: 0, total: 5000 });
    const pipeline = await screen.findByRole("group", { name: "Pipeline" });
    // Fetch and parse are over, and so is the stage between them that sent no report.
    expect(within(pipeline).getAllByText("100 %")).toHaveLength(3);
    const resolving = within(pipeline).getByRole("progressbar", { name: "Resolve dependencies" });
    expect(resolving).not.toHaveAttribute("aria-valuenow");
    expect(resolving).toHaveAccessibleDescription(/cannot be measured/);
    expect(within(pipeline).getByRole("progressbar", { name: "Parse" })).toHaveAttribute(
      "aria-valuenow",
      "100",
    );
    FakeSocket.last?.send({ ...RUNNING, stage: "resolve", done: 2500, total: 5000 });
    expect(await within(pipeline).findByText("50 %")).toBeInTheDocument();
    expect(resolving).toHaveAttribute("aria-valuenow", "50");
    expect(within(pipeline).queryByText(/cannot be measured/)).toBeNull();
    stop();
  });

  it("picks up a scan that was running before the page was loaded", async () => {
    setLanguage("en");
    const stop = await shownRunning();
    expect(await screen.findByText("Scan starting")).toBeInTheDocument();
    expect(screen.getByText(/The progress shows up with the next report/)).toBeInTheDocument();
    // What the server replays when the stream opens: the stages that are over and the open one.
    FakeSocket.last?.send({ ...RUNNING, stage: "fetch", done: 1, total: 1, elapsed_ms: 900 });
    FakeSocket.last?.send({ ...RUNNING, stage: "analyze", done: 50, total: 100, elapsed_ms: 5000 });
    expect(await screen.findByText("Scan running")).toBeInTheDocument();
    expect(screen.getAllByText("50 %")).toHaveLength(2);
    stop();
  });

  it("shows the time a stage took as the server measured it", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({ ...RUNNING, stage: "fetch", done: 1, total: 1, elapsed_ms: 1200 });
    FakeSocket.last?.send({ ...RUNNING, stage: "analyze", elapsed_ms: 40 });
    const pipeline = await screen.findByRole("group", { name: "Pipeline" });
    expect(within(pipeline).getByText("1.2 s")).toBeInTheDocument();
    stop();
  });

  it("says so when a scan fails", async () => {
    setLanguage("en");
    const stop = await shown();
    FakeSocket.last?.send({
      type: "scan_progressed",
      project: 1,
      stage: "analyze",
      done: 1,
      total: 9,
    });
    FakeSocket.last?.send({ type: "scan_stopped", project: 1, reason: "failed", code: "PRS-101" });
    expect(await screen.findByText("Scan failed")).toBeInTheDocument();
    stop();
  });

  it("is written in German too", async () => {
    setLanguage("de");
    const stop = await shown();
    expect(await screen.findByText("Kein Scan läuft")).toBeInTheDocument();
    openPerformance();
    expect(screen.getByText("Leistungsziele")).toBeInTheDocument();
    expect(screen.getAllByText("Ziel < 300 ms")).toHaveLength(2);
    stop();
  });

  it("asks for a first project when there is none", async () => {
    setLanguage("en");
    serve({ "projects.list": () => answer([]), "status.info": () => answer(STATUS) });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("No projects yet")).toBeInTheDocument();
  });
});
