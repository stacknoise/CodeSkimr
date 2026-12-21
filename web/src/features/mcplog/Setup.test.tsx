import { render, screen, fireEvent, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

const listed = vi.hoisted(() => ({ rows: [] as unknown[] }));
vi.mock("../projects/projects", () => ({ projects: () => listed.rows }));

import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { setLanguage } from "../../shared/i18n/i18n";
import { McpPanel } from "./McpPanel";
import { resetSetup } from "./setupStore";
import { resetMcpLog, setMcpLive } from "./store";

useServerSession();

const LOG = {
  schema: 1,
  calls: [],
  matching: 0,
  clients: [],
  tools: [],
  projects: [],
};
const SETTINGS = { schema: 1, enabled: true, stdio: true, http: true, level: "params_short" };
const PARTS = {
  parts: [
    { id: "mcp", file: ".mcp.json", format: "json", content: '{"mcpServers": {}}' },
    { id: "instructions", file: "CLAUDE.md", format: "markdown", content: "## CodeSkimr" },
    { id: "hooks", file: ".claude/settings.json", format: "json", content: '{"hooks": {}}' },
  ],
};

function serveSetup() {
  serve({
    "mcp_log.list": () => answer(LOG),
    "mcp_log.settings": () => answer(SETTINGS),
    "agent_setup.get": () => answer(PARTS),
    "projects.groups": () => answer(groupsOf.value),
  });
}

const groupsOf: { value: { main: number; subs: { project: number; path: string }[] }[] } = {
  value: [],
};

function lastBody(): Record<string, unknown> {
  const calls = fetchMock.mock.calls.filter(([path]) => String(path).endsWith("agent_setup.get"));
  return JSON.parse(calls[calls.length - 1]?.[1].body);
}

async function openSetup() {
  render(() => <McpPanel />);
  fireEvent.click(await screen.findByRole("tab", { name: "Set up an agent" }));
}

beforeEach(() => {
  setLanguage("en");
  resetMcpLog();
  resetSetup();
  setMcpLive(false);
  listed.rows = [
    { id: 7, name: "shop", kind: "folder", location: "/work/shop" },
    { id: 8, name: "lib", kind: "git", location: "https://example.org/lib.git" },
  ];
});

describe("the tab Set up an agent of the MCP settings", () => {
  it("is the second tab of the MCP settings next to the first one", async () => {
    serveSetup();
    render(() => <McpPanel />);
    expect(await screen.findByRole("tab", { name: "Set up MCP" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    fireEvent.click(screen.getByRole("tab", { name: "Set up an agent" }));
    expect(await screen.findByLabelText("Project folder")).toBeInTheDocument();
  });

  it("asks for a folder first and reads nothing without one", async () => {
    serveSetup();
    await openSetup();
    expect(await screen.findByText(/Choose a project or enter a folder/)).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("agent_setup.get"))).toBe(
      false,
    );
  });

  it("offers folder and Git projects and fills the folder from one", async () => {
    serveSetup();
    await openSetup();
    const choice = await screen.findByLabelText("Project");
    expect(screen.getByRole("option", { name: "shop" })).toBeInTheDocument();
    expect(screen.getByRole("option", { name: "lib" })).toBeInTheDocument();
    fireEvent.change(choice, { target: { value: "/work/shop" } });
    expect(await screen.findByText("Put this into .mcp.json")).toBeInTheDocument();
    expect(screen.getByLabelText("Project folder")).toHaveValue("/work/shop");
    fireEvent.click(screen.getByRole("tab", { name: "CLAUDE.md" }));
    expect(screen.getByText("Put this into CLAUDE.md")).toBeInTheDocument();
    expect(bodyOf("agent_setup.get")).toEqual({ folder: "/work/shop", core_tools: false });
  });

  it("names a Git project by its number and shows its name", async () => {
    serveSetup();
    await openSetup();
    fireEvent.change(await screen.findByLabelText("Project"), { target: { value: "8" } });
    expect(await screen.findByText("Put this into .mcp.json")).toBeInTheDocument();
    expect(screen.getByLabelText("Project folder")).toHaveValue("8");
    expect(screen.getByRole("option", { name: "lib", selected: true })).toBeInTheDocument();
    expect(bodyOf("agent_setup.get")).toEqual({ folder: "8", core_tools: false });
  });

  it("lists sub projects indented below their main project", async () => {
    groupsOf.value = [{ main: 7, subs: [{ project: 9, path: "web" }] }];
    listed.rows = [
      { id: 9, name: "Web", kind: "folder", location: "/work/shop/web" },
      { id: 8, name: "lib", kind: "git", location: "https://example.org/lib.git" },
      { id: 7, name: "shop", kind: "folder", location: "/work/shop" },
    ];
    serveSetup();
    await openSetup();
    await screen.findByLabelText("Project");
    await waitFor(() => {
      const names = screen.getAllByRole("option").map((option) => option.textContent);
      expect(names).toEqual(["Choose a project", "lib", "shop", "\u00a0\u00a0\u00a0Web"]);
    });
    groupsOf.value = [];
  });

  it("asks again with the short tool list when the switch is on", async () => {
    serveSetup();
    await openSetup();
    fireEvent.input(await screen.findByLabelText("Project folder"), {
      target: { value: "/work/shop" },
    });
    await screen.findByText("Put this into .mcp.json");
    fireEvent.click(screen.getByRole("switch", { name: "Short tool list" }));
    await waitFor(() => expect(lastBody().core_tools).toBe(true));
  });

  it("copies a text to the clipboard and says so", async () => {
    serveSetup();
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    await openSetup();
    fireEvent.input(await screen.findByLabelText("Project folder"), {
      target: { value: "/work/shop" },
    });
    await screen.findByText("Put this into .mcp.json");
    fireEvent.click(screen.getByRole("tab", { name: "CLAUDE.md" }));
    fireEvent.click(screen.getByRole("button", { name: "Copy" }));
    await waitFor(() => expect(writeText).toHaveBeenCalledWith("## CodeSkimr"));
    expect(await screen.findByRole("button", { name: "Copied" })).toBeInTheDocument();
  });

  it("shows the code of a failed read", async () => {
    serve({
      "mcp_log.list": () => answer(LOG),
      "mcp_log.settings": () => answer(SETTINGS),
      "agent_setup.get": () => answer({ code: "REQ-101" }, 400),
    });
    await openSetup();
    fireEvent.input(await screen.findByLabelText("Project folder"), {
      target: { value: "/work/shop" },
    });
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });
});
