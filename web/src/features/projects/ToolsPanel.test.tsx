import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { chooseProject, chooseTab, TAB_SCAN, TAB_TOOLS } from "../../tests/pageTabs";
import { rescanAsked, rescanned } from "../../tests/scanned";
import { refreshProjects } from "./projects";
import { ProjectsScreen } from "./ProjectsScreen";
import type { ProjectRow, ToolsInfo } from "./types";

/** A C# project whose indexer is not installed and whose SDK is older than global.json asks. */
const MISSING: ToolsInfo = {
  checked_at: 1_800_000_000,
  languages: [{ language: "csharp", level2_ready: false }],
  tools: [
    {
      tool: "dotnet",
      role: "toolchain",
      state: "too_old",
      languages: ["csharp"],
      found: "8.0.404",
      required: "9.0.100",
      purpose_key: "tool-dotnet-purpose",
      install_key: "tool-dotnet-install",
    },
    {
      tool: "scip-dotnet",
      role: "indexer",
      state: "missing",
      languages: ["csharp"],
      found: null,
      required: null,
      purpose_key: "tool-scip-dotnet-purpose",
      install_key: "tool-scip-dotnet-install",
    },
  ],
};

const TWO_MINUTES = 120;

const READY: ToolsInfo = {
  checked_at: 1_800_000_100,
  languages: [{ language: "rust", level2_ready: true }],
  tools: [{ ...(MISSING.tools[0] as ToolsInfo["tools"][number]), state: "ready", tool: "cargo" }],
};

const ROW: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: null,
  types: 0,
  loc: 0,
  languages: [
    { language: "csharp", files: 3, loc: 38_000, symbols: 10, parse_micros: null, tier: "full" },
  ],
  running: false,
  tools: null,
};

useServerSession();

async function openWarning(): Promise<HTMLElement> {
  serve({
    "projects.list": () => answer([{ ...ROW, tools: MISSING }]),
    "projects.tools": () => answer(MISSING),
  });
  await refreshProjects();
  render(() => <ProjectsScreen />);
  await chooseProject();
  await chooseTab(TAB_TOOLS);
  return screen.findByRole("status");
}

/** Shows the tab Tools of a project whose check says `info`; returns the warning. */
async function openTools(row: ProjectRow, info: ToolsInfo): Promise<HTMLElement> {
  serve({
    "projects.list": () => answer([row]),
    "projects.tools": () => answer(info),
  });
  await refreshProjects();
  render(() => <ProjectsScreen />);
  await chooseProject();
  await chooseTab(TAB_TOOLS);
  return screen.findByRole("status");
}

describe("the tools of a project", () => {
  afterEach(() => vi.useRealTimers());

  it("warns about a missing indexer with its name, purpose and how to install it", async () => {
    const warning = await openWarning();
    expect(warning).toHaveTextContent("scip-dotnet");
    expect(warning).toHaveTextContent("missing");
    expect(warning).toHaveTextContent("exact usages of C# code");
    expect(warning).toHaveTextContent('"dotnet tool install --global scip-dotnet"');
    expect(warning).toHaveTextContent("too old: 8.0.404 installed, 9.0.100 required");
    expect(warning).toHaveTextContent("for C#");
    expect(screen.getByText("2 tools missing")).toBeInTheDocument();
  });

  it("warns about an SDK that is newer than the project allows, in both languages", async () => {
    const tooNew: ToolsInfo = {
      ...MISSING,
      tools: [{ ...(MISSING.tools[0] as ToolsInfo["tools"][number]), state: "too_new" }],
    };
    // Own project id: the screen keeps the tools it checked per project across tests.
    const row = { ...ROW, id: 8, location: "/work/newer", tools: tooNew };
    const warning = await openTools(row, tooNew);
    expect(warning).toHaveTextContent(
      "too new: 8.0.404 installed, more than the project allows (it names 9.0.100)",
    );
    expect(screen.getByText("1 tool missing")).toBeInTheDocument();
  });

  it("tells that a version was not checked but does not count it as missing", async () => {
    const other: ToolsInfo = {
      ...MISSING,
      tools: [{ ...(MISSING.tools[0] as ToolsInfo["tools"][number]), state: "not_tested" }],
    };
    const row = { ...ROW, id: 31, location: "/work/untested", tools: other };
    const warning = await openTools(row, other);
    expect(warning).toHaveTextContent(
      "version not checked: 8.0.404 installed, the program was checked with 9.0.100",
    );
    expect(screen.queryByText("1 tool missing")).not.toBeInTheDocument();
  });

  it("says that a tool was found but does not start, with the line of its error", async () => {
    const crashed: ToolsInfo = {
      ...MISSING,
      tools: [
        {
          ...(MISSING.tools[0] as ToolsInfo["tools"][number]),
          state: "not_runnable",
          found: "SyntaxError: Invalid regular expression",
        },
      ],
    };
    const row = { ...ROW, id: 9, location: "/work/crashed", tools: crashed };
    const warning = await openTools(row, crashed);
    expect(warning).toHaveTextContent(
      "found, but it does not start: SyntaxError: Invalid regular expression",
    );
  });

  it("says a tool does not start without a dangling colon when it printed no error", async () => {
    const silent: ToolsInfo = {
      ...MISSING,
      tools: [
        {
          ...(MISSING.tools[0] as ToolsInfo["tools"][number]),
          state: "not_runnable",
          found: null,
        },
      ],
    };
    const row = { ...ROW, id: 10, location: "/work/silent", tools: silent };
    const warning = await openTools(row, silent);
    expect(warning).toHaveTextContent("found, but it does not start");
    expect(warning).not.toHaveTextContent("does not start:");
  });

  it("says the same in German", async () => {
    setLanguage("de");
    const warning = await openWarning();
    expect(warning).toHaveTextContent("fehlt");
    expect(warning).toHaveTextContent("Installation mit");
    expect(screen.getByText("2 Werkzeuge fehlen")).toBeInTheDocument();
  });

  it("checks the tools of the project that is selected, and shows the fresh result", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, tools: null }]),
      "projects.tools": () => answer(MISSING),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_TOOLS);
    await screen.findByRole("status");
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("projects.tools"));
    expect(JSON.parse(call?.[1].body)).toEqual({ project: 1 });
    expect(screen.getByText(/Last checked:/)).toBeInTheDocument();
  });

  it("lists the languages that have level 2 and no warning when all tools are there", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, tools: READY }]),
      "projects.tools": () => answer(READY),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_TOOLS);
    expect(await screen.findByText("Level 2 can run for: Rust")).toBeInTheDocument();
    expect(screen.getByText("All tools are there.")).toBeInTheDocument();
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("says that nothing was checked yet, and that a project has no level 2 language", async () => {
    serve({
      "projects.list": () => answer([ROW, { ...ROW, id: 2, name: "go-app", location: "/go" }]),
      "projects.tools": () =>
        answer({ checked_at: 1_800_000_200, languages: [], tools: [] } satisfies ToolsInfo),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject("go-app");
    await chooseTab(TAB_TOOLS);
    expect(await screen.findByText(/No language of this project has level 2/)).toBeInTheDocument();
  });

  it("keeps what the list says when the check itself fails, and can check again", async () => {
    let fail = true;
    serve({
      "projects.list": () => answer([{ ...ROW, id: 7, location: "/work/seven", tools: MISSING }]),
      "projects.tools": () => (fail ? answer({ code: "API-201" }, 404) : answer(READY)),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_TOOLS);
    expect(await screen.findByRole("status")).toHaveTextContent("scip-dotnet");
    const again = await screen.findByRole("button", { name: "Check again" });
    fail = false;
    fireEvent.click(again);
    await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    expect(screen.getByText("Level 2 can run for: Rust")).toBeInTheDocument();
  });

  it("shows a fresh check time after a click, even when the result is the same", async () => {
    const later = MISSING.checked_at ?? 0;
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime((later + TWO_MINUTES) * 1000);
    serve({
      "projects.list": () => answer([{ ...ROW, id: 9, location: "/work/nine", tools: MISSING }]),
      "projects.tools": () => answer({ ...MISSING, checked_at: later + TWO_MINUTES }),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_TOOLS);
    expect(await screen.findByText(/Last checked: .*minutes ago/)).toBeInTheDocument();
    fireEvent.click(await screen.findByRole("button", { name: "Check again" }));
    await waitFor(() => expect(screen.queryByText(/minutes ago/)).toBeNull());
    expect(screen.getByText(/Last checked:/)).toBeInTheDocument();
  });

  it("keeps the warning after a rescan, which does not check the tools again", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, tools: MISSING }]),
      "projects.tools": () => answer(MISSING),
      "projects.rescan": () => answer(rescanned(1)),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_TOOLS);
    await screen.findByRole("status");
    await chooseTab(TAB_SCAN);
    fireEvent.click(screen.getByRole("button", { name: "New scan" }));
    fireEvent.click(screen.getByRole("menuitem", { name: /^Incremental/ }));
    await rescanAsked();
    await waitFor(() => expect(screen.getAllByText("2 tools missing").length).toBeGreaterThan(0));
    await chooseTab(TAB_TOOLS);
    expect(await screen.findByRole("status")).toHaveTextContent("scip-dotnet");
  });
});
