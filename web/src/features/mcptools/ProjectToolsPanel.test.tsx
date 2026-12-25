import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { ProjectToolsPanel } from "./ProjectToolsPanel";

useServerSession();

const GROUPS = [
  {
    group: "check_scan",
    writes: false,
    tools: [
      { name: "rescan", on: false, locked: true },
      { name: "check_rules", on: true },
    ],
  },
  {
    group: "write_explanations",
    writes: true,
    tools: [{ name: "sync_explanations", on: true, older_off: true }],
  },
];
const shown = (own: boolean) => answer({ schema: 1, own, groups: GROUPS });

function open() {
  render(() => <ProjectToolsPanel project={7} name="Shop" />);
}

describe("ProjectToolsPanel", () => {
  it("names the project and asks for its switches", async () => {
    serve({ "mcp_tools.project_get": () => shown(false) });
    open();
    expect(await screen.findByText("MCP tools for Shop")).toBeTruthy();
    expect(bodyOf("mcp_tools.project_get")).toEqual({ project: 7 });
  });

  it("greys out a tool of the app that is off and says why", async () => {
    serve({ "mcp_tools.project_get": () => shown(false) });
    open();
    const locked = await screen.findByRole("switch", { name: "rescan" });
    expect(
      (locked as HTMLInputElement).disabled || locked.getAttribute("aria-disabled"),
    ).toBeTruthy();
    expect(screen.getByText("Older switch off")).toBeTruthy();
  });

  it("sends the project with a change and resets only when the project has values", async () => {
    serve({
      "mcp_tools.project_get": () => shown(true),
      "mcp_tools.project_set": () => shown(true),
      "mcp_tools.project_reset": () => shown(false),
    });
    open();
    fireEvent.click(await screen.findByRole("switch", { name: "check_rules" }));
    await screen.findByText("MCP tools for Shop");
    expect(bodyOf("mcp_tools.project_set")).toEqual({
      project: 7,
      tools: ["check_rules"],
      on: false,
    });
    fireEvent.click(screen.getByRole("button", { name: "Reset to the values of the app" }));
    await screen.findByText("MCP tools for Shop");
    expect(bodyOf("mcp_tools.project_reset")).toEqual({ project: 7 });
  });
});
