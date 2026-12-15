import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const projectRows = vi.hoisted(() => vi.fn().mockReturnValue([]));
vi.mock("../projects/projects", () => ({ projects: projectRows }));

import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { setLanguage } from "../../shared/i18n/i18n";
import { McpLogScreen, resetMcpScreen } from "./McpLogScreen";
import { resetMcpLog, setMcpLive } from "./store";
import type { McpStats } from "./types";
import { resetMcpUsage } from "./usageStore";

useServerSession();

const STATS: McpStats = {
  schema: 1,
  calls: 12,
  errors: 3,
  error_per_mille: 250,
  response_bytes: 24_000,
  approx_tokens: 6_000,
  sessions_total: 2,
  median_calls_per_session: 6,
  sessions: [
    {
      client: "claude-code 2.1",
      project: 7,
      first_ms: 1_700_000_000_000,
      last_ms: 1_700_000_100_000,
      calls: 12,
      errors: 3,
      response_bytes: 24_000,
      tools: 2,
    },
  ],
  tools: [
    {
      tool: "find_usages",
      calls: 8,
      errors: 3,
      response_bytes: 16_000,
      median_bytes: 2_000,
      high_bytes: 4_000,
      median_duration_ms: 12,
    },
    {
      tool: "get_symbol",
      calls: 4,
      errors: 0,
      response_bytes: 8_000,
      median_bytes: 2_000,
      high_bytes: 3_000,
      median_duration_ms: 7,
    },
  ],
  never_called: ["find_tests", "rescan"],
  tools_offered: 4,
  tool_list_bytes: 74_000,
  tool_list_approx_tokens: 18_500,
};

const LOG = {
  schema: 1,
  calls: [],
  matching: 12,
  clients: ["claude-code 2.1"],
  tools: ["find_usages", "get_symbol"],
  projects: [7],
};

const SETTINGS = { schema: 1, enabled: true, stdio: true, http: true, level: "params_short" };

function lastStatsBody(): Record<string, unknown> {
  const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith("mcp_log.stats"));
  return JSON.parse(String(calls.at(-1)?.[1].body));
}

function serveStats(stats: McpStats = STATS) {
  serve({
    "mcp_log.list": () => answer(LOG),
    "mcp_log.settings": () => answer(SETTINGS),
    "mcp_log.stats": () => answer(stats),
  });
}

async function openUsage() {
  render(() => <McpLogScreen />);
  fireEvent.click(await screen.findByRole("tab", { name: "Usage" }));
}

beforeEach(() => {
  setLanguage("en");
  resetMcpLog();
  resetMcpScreen();
  resetMcpUsage();
  setMcpLive(false);
  projectRows.mockReturnValue([{ id: 7, name: "app" }]);
});

describe("the tab Usage of the MCP log", () => {
  it("shows the figures, the tools, the tools nobody called and the sessions", async () => {
    serveStats();
    await openUsage();
    await screen.findByText("find_usages");
    expect(screen.getByText("3 (25.0 %)")).toBeInTheDocument();
    expect(screen.getByText("find_tests, rescan")).toBeInTheDocument();
    expect(screen.getByText("The newest 1 of 2 sessions.")).toBeInTheDocument();
    const tables = screen.getAllByRole("table");
    expect(within(tables[1] as HTMLElement).getByText("app")).toBeInTheDocument();
  });

  it("sends the filter to the server and reads again", async () => {
    serveStats();
    await openUsage();
    await screen.findByText("find_usages");
    expect(lastStatsBody()).toEqual({});
    fireEvent.change(screen.getByLabelText("Tool"), { target: { value: "find_usages" } });
    await waitFor(() => expect(lastStatsBody().tool).toBe("find_usages"));
    fireEvent.click(screen.getByRole("switch", { name: "Errors only" }));
    await waitFor(() => expect(lastStatsBody().errors_only).toBe(true));
  });

  it("says so when there is nothing to add up", async () => {
    serveStats({ ...STATS, calls: 0, tools: [], sessions: [], sessions_total: 0 });
    await openUsage();
    expect(await screen.findByText("There are no calls to add up yet.")).toBeInTheDocument();
  });

  it("says that every tool was called when none is missing", async () => {
    serveStats({ ...STATS, never_called: [] });
    await openUsage();
    expect(
      await screen.findByText("Every tool of the server was called at least once."),
    ).toBeInTheDocument();
  });

  it("shows the code of a failed read", async () => {
    serve({
      "mcp_log.list": () => answer(LOG),
      "mcp_log.settings": () => answer(SETTINGS),
    });
    await openUsage();
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });
});
