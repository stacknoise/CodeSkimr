import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { ToolsPanel } from "./ToolsPanel";

useServerSession();

const tool = (name: string, on = true) => ({ name, on });
const TOOLS = {
  schema: 1,
  groups: [
    {
      group: "search_read",
      writes: false,
      tools: [tool("get_instructions"), tool("search_symbols")],
    },
    { group: "check_scan", writes: false, tools: [tool("rescan"), tool("check_rules")] },
    { group: "write_explanations", writes: true, tools: [tool("sync_explanations")] },
  ],
};

describe("ToolsPanel", () => {
  it("lists the groups with their tools and how many are on", async () => {
    serve({ "mcp_tools.app_get": () => answer(TOOLS) });
    render(() => <ToolsPanel />);
    expect((await screen.findAllByText("Check and scan")).length).toBe(2);
    expect(screen.getByText("rescan")).toBeTruthy();
    expect(screen.getAllByText("2 of 2 on").length).toBe(2);
  });

  it("switches one tool and sends only that tool", async () => {
    serve({
      "mcp_tools.app_get": () => answer(TOOLS),
      "mcp_tools.app_set": () =>
        answer({
          ...TOOLS,
          groups: [
            TOOLS.groups[0],
            { ...TOOLS.groups[1], tools: [tool("rescan", false), tool("check_rules")] },
            TOOLS.groups[2],
          ],
        }),
    });
    render(() => <ToolsPanel />);
    fireEvent.click(await screen.findByRole("switch", { name: "rescan" }));
    expect(await screen.findByText("1 of 2 on")).toBeTruthy();
    expect(bodyOf("mcp_tools.app_set")).toEqual({ tools: ["rescan"], on: false });
  });

  it("switches a whole group with its own switch", async () => {
    serve({
      "mcp_tools.app_get": () => answer(TOOLS),
      "mcp_tools.app_set": () => answer(TOOLS),
    });
    render(() => <ToolsPanel />);
    fireEvent.click(await screen.findByRole("switch", { name: "Write explanations" }));
    await screen.findAllByText("Write explanations");
    expect(bodyOf("mcp_tools.app_set")).toEqual({ tools: ["sync_explanations"], on: false });
  });

  it("keeps the group of reading on and the tool of the rules switched on", async () => {
    serve({ "mcp_tools.app_get": () => answer(TOOLS) });
    render(() => <ToolsPanel />);
    // The group of reading starts folded in; its tools show when it is folded out.
    expect((await screen.findAllByText("Search and read")).length).toBe(2);
    expect(screen.queryByRole("switch", { name: "get_instructions" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Fold out Search and read" }));
    const rules = await screen.findByRole("switch", { name: "get_instructions" });
    expect(rules.getAttribute("aria-disabled")).toBe("true");
    expect(screen.queryByRole("switch", { name: "Search and read" })).toBeNull();
    expect(screen.getByText("Stays on")).toBeTruthy();
  });

  it("folds a group in and out", async () => {
    serve({ "mcp_tools.app_get": () => answer(TOOLS) });
    render(() => <ToolsPanel />);
    expect(await screen.findByText("rescan")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Fold in Check and scan" }));
    expect(screen.queryByText("rescan")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Fold out Check and scan" }));
    expect(screen.getByText("rescan")).toBeTruthy();
  });

  it("says so when the switches cannot be read", async () => {
    serve({ "mcp_tools.app_get": () => answer({ code: "STO-601" }, 500) });
    render(() => <ToolsPanel />);
    expect(await screen.findByRole("alert")).toBeTruthy();
  });
});
