import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const projectRows = vi.hoisted(() => vi.fn());
vi.mock("../projects/projects", () => ({ projects: projectRows }));

import { setLanguage } from "../../shared/i18n/i18n";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { McpLogScreen, resetMcpScreen } from "./McpLogScreen";
import { splitClient } from "./names";
import { McpPanel } from "./McpPanel";
import { loadMcpLog, resetMcpLog, setMcpLive } from "./store";
import type { McpCall, McpSettings } from "./types";

const ANSWER_TEXT = "pub fn run() {}";

useServerSession();

function call(over: Partial<McpCall>): McpCall {
  return {
    id: 1,
    at_ms: 1_700_000_000_000,
    client: "claude-code 2.1",
    transport: "stdio",
    tool: "get_symbol",
    project: 7,
    symbol: "app::run",
    params: { depth: 2 },
    duration_ms: 38,
    response_bytes: 4_100,
    result_count: 14,
    snapshot: 212,
    code: null,
    has_answer: false,
    ...over,
  };
}

const CALLS: McpCall[] = [
  call({
    id: 3,
    tool: "find_usages",
    symbol: "app::util",
    duration_ms: 9,
    code: "MCP-202",
    reason: "missing field depth",
  }),
  call({ id: 2, client: "cursor 0.4", tool: "search_symbols", symbol: null, params: null }),
  call({ id: 1 }),
];

const SETTINGS: McpSettings = {
  schema: 1,
  enabled: true,
  stdio: true,
  http: true,
  level: "params_short",
  answers: "discard",
  levels: ["off", "metadata", "params_short", "params_full"],
  rows: 3,
  bytes: 2_048,
  keep_ms: 604_800_000,
  keep_count: 10_000,
  keep_bytes: 67_108_864,
};

const LOG = {
  schema: 1,
  calls: CALLS,
  matching: 3,
  clients: ["claude-code 2.1", "cursor 0.4"],
  tools: ["search_symbols", "find_usages", "get_symbol"],
  projects: [7],
};

function lastListBody(): Record<string, unknown> {
  const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith("mcp_log.list"));
  return JSON.parse(String(calls.at(-1)?.[1].body));
}

function serveLog(settings: McpSettings = SETTINGS) {
  serve({
    "mcp_log.list": () => answer(LOG),
    "mcp_log.settings": () => answer(settings),
    "mcp_log.settings_set": () => answer({ ...settings, enabled: false }),
    "mcp_log.clear": () => answer({ cleared: 3 }),
    "mcp_log.answer": () => answer({ schema: 1, id: 2, text: ANSWER_TEXT, cut: false }),
  });
}

beforeEach(() => {
  setLanguage("en");
  resetMcpLog();
  resetMcpScreen();
  setMcpLive(false);
  projectRows.mockReturnValue([{ id: 7, name: "app" }]);
});

describe("the screen MCP log", () => {
  it("shows the calls with their project name and the code of a failure", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    expect(screen.getByText("3 of 3 calls")).toBeInTheDocument();
    expect(screen.getAllByText("app").length).toBeGreaterThan(0);
    expect(screen.getByText("MCP-202")).toBeInTheDocument();
  });

  it("sends the filter and the sort to the server, which filters and sorts before it cuts", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    expect(lastListBody().errors_only).toBeUndefined();
    fireEvent.click(screen.getByRole("switch", { name: "Errors only" }));
    await waitFor(() => expect(lastListBody().errors_only).toBe(true));
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: " util " } });
    await waitFor(() => expect(lastListBody().search).toBe("util"));
    fireEvent.change(screen.getByLabelText("Tool"), { target: { value: "find_usages" } });
    await waitFor(() => expect(lastListBody().tool).toBe("find_usages"));
    fireEvent.click(screen.getByRole("button", { name: /^Time taken/ }));
    await waitFor(() =>
      expect(lastListBody().sort).toEqual({ column: "duration", descending: true }),
    );
  });

  it("filters the client by its name only and offers the version as a filter of its own", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    const names = Array.from(screen.getByLabelText("Client").querySelectorAll("option")).map(
      (option) => option.textContent,
    );
    expect(names).toEqual(["All", "claude-code", "cursor"]);
    fireEvent.change(screen.getByLabelText("Client"), { target: { value: "cursor" } });
    await waitFor(() => expect(lastListBody().client).toBe("cursor"));
    fireEvent.change(screen.getByLabelText("Version"), { target: { value: "0.4" } });
    await waitFor(() => expect(lastListBody().client_version).toBe("0.4"));
  });

  it("sorts the column Version by the stored client text, which the server knows", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: /^Version/ }));
    await waitFor(() =>
      expect(lastListBody().sort).toEqual({ column: "client", descending: false }),
    );
  });

  it("says how many calls match the filter, not how many were read", async () => {
    serve({
      "mcp_log.list": () => answer({ ...LOG, matching: 4_200 }),
      "mcp_log.settings": () => answer(SETTINGS),
    });
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    expect(screen.getByText("3 of 4,200 calls")).toBeInTheDocument();
  });

  it("offers the values of a dropdown alphabetically after All", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    const tools = screen.getByLabelText("Tool") as HTMLSelectElement;
    expect([...tools.options].map((option) => option.text)).toEqual([
      "All",
      "find_usages",
      "get_symbol",
      "search_symbols",
    ]);
  });

  it("opens the dialog of a call from its tool and shows its parameters as text; the answer button is off", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    const table = await screen.findByRole("table");
    expect(screen.queryByRole("complementary")).toBeNull();
    fireEvent.click(within(table).getByRole("button", { name: "search_symbols" }));
    const panel = screen.getByRole("dialog");
    expect(within(panel).getByText(/No parameters were recorded/)).toBeInTheDocument();
    const answerButton = within(panel).getByRole("button", { name: "Show answer" });
    expect(answerButton).toBeDisabled();
    expect(answerButton).toHaveAttribute("title", expect.stringMatching(/No answer is stored/));
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("names the reason of a failed call in its dialog, and a call without one shows none", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    const table = await screen.findByRole("table");
    fireEvent.click(within(table).getByRole("button", { name: "find_usages" }));
    expect(within(screen.getByRole("dialog")).getByText("missing field depth")).toBeInTheDocument();
    fireEvent.keyDown(document, { key: "Escape" });
    fireEvent.click(within(table).getByRole("button", { name: "search_symbols" }));
    expect(within(screen.getByRole("dialog")).queryByText("Reason")).toBeNull();
  });

  it("keeps the dialog of a call open when a live reading no longer lists the call", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "find_usages" }));
    serve({
      "mcp_log.list": () => answer({ ...LOG, calls: [], matching: 0 }),
      "mcp_log.settings": () => answer(SETTINGS),
    });
    await loadMcpLog();
    expect(screen.getByRole("dialog")).toBeInTheDocument();
  });

  it("reads the stored answer of a call when its button is pressed", async () => {
    serve({
      "mcp_log.list": () =>
        answer({ ...LOG, calls: [call({ id: 2, tool: "get_context", has_answer: true })] }),
      "mcp_log.settings": () => answer(SETTINGS),
      "mcp_log.answer": () => answer({ schema: 1, id: 2, text: ANSWER_TEXT, cut: true }),
    });
    render(() => <McpLogScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "get_context" }));
    const dialog = screen.getByRole("dialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "Show answer" }));
    expect(await within(dialog).findByText(ANSWER_TEXT)).toBeInTheDocument();
    expect(bodyOf("mcp_log.answer")).toEqual({ id: 2 });
    expect(within(dialog).getByText(/cut at 16 KB/)).toBeInTheDocument();
  });

  it("asks before it keeps answers and sends the choice", async () => {
    serveLog();
    render(() => <McpPanel />);
    fireEvent.click(await screen.findByRole("switch", { name: "Keep answers" }));
    expect(screen.getByRole("alert")).toHaveTextContent("Keep answers?");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("settings_set"))).toBe(
      false,
    );
    fireEvent.click(screen.getByRole("button", { name: "Keep answers" }));
    await waitFor(() => expect(bodyOf("mcp_log.settings_set")).toEqual({ answers: "keep" }));
  });

  it("greys out the symbol of a call without a project and says why", async () => {
    serve({
      "mcp_log.list": () => answer({ ...LOG, calls: [call({ project: null })], matching: 1 }),
      "mcp_log.settings": () => answer(SETTINGS),
    });
    render(() => <McpLogScreen />);
    const link = await screen.findByRole("button", { name: "app::run" });
    expect(link).toBeDisabled();
    expect(link).toHaveAttribute("title", expect.stringMatching(/names no project/));
  });

  it("asks before it empties the log", async () => {
    serveLog();
    render(() => <McpLogScreen />);
    await screen.findByRole("table");
    fireEvent.click(screen.getByRole("button", { name: "Clear log" }));
    expect(screen.getByRole("alert")).toHaveTextContent("Delete all 3 recorded calls?");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("mcp_log.clear"))).toBe(
      false,
    );
    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("mcp_log.clear"))).toBe(
        true,
      ),
    );
  });

  it("says that MCP is off", async () => {
    serveLog({ ...SETTINGS, enabled: false });
    render(() => <McpLogScreen />);
    expect(await screen.findByText(/MCP is switched off/)).toBeInTheDocument();
  });
});

describe("the tab MCP", () => {
  it("asks before it switches MCP off, and does nothing when the answer is no", async () => {
    serveLog();
    render(() => <McpPanel />);
    fireEvent.click(await screen.findByRole("switch", { name: "MCP is on" }));
    expect(screen.getByRole("alert")).toHaveTextContent("Switch MCP off?");
    expect(screen.getByRole("switch", { name: "MCP is on" })).toBeChecked();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("settings_set"))).toBe(
      false,
    );
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("alert")).toBeNull();
    fireEvent.click(screen.getByRole("switch", { name: "MCP is on" }));
    fireEvent.click(screen.getByRole("button", { name: "Switch off" }));
    await waitFor(() => expect(bodyOf("mcp_log.settings_set")).toEqual({ enabled: false }));
  });

  it("changes the level, and asks first for full parameters", async () => {
    serveLog();
    render(() => <McpPanel />);
    fireEvent.change(await screen.findByRole("combobox", { name: "What the log keeps" }), {
      target: { value: "params_full" },
    });
    expect(screen.getByRole("alert")).toHaveTextContent("Keep full parameters?");
    fireEvent.click(screen.getByRole("button", { name: "Keep full parameters" }));
    await waitFor(() => expect(bodyOf("mcp_log.settings_set")).toEqual({ level: "params_full" }));
  });

  it("changes a level without a question", async () => {
    serveLog();
    render(() => <McpPanel />);
    fireEvent.change(await screen.findByRole("combobox", { name: "What the log keeps" }), {
      target: { value: "metadata" },
    });
    await waitFor(() => expect(bodyOf("mcp_log.settings_set")).toEqual({ level: "metadata" }));
  });
});

describe("splitClient", () => {
  it("separates the name from a version and leaves a text without a version whole", () => {
    expect(splitClient("claude-code 2.1")).toEqual({ name: "claude-code", version: "2.1" });
    expect(splitClient("My Agent 0.1.0")).toEqual({ name: "My Agent", version: "0.1.0" });
    expect(splitClient("curl")).toEqual({ name: "curl", version: "" });
    expect(splitClient("Mozilla compatible")).toEqual({ name: "Mozilla compatible", version: "" });
  });
});
