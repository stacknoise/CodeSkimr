import { fireEvent, render, screen } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { AgentPanel } from "./AgentPanel";

useServerSession();

const COUNTS = { missing: 5, outdated: 2, current: 1 };
const OFF = { agent_write: "off", values: ["off", "on"], kept: 3, counts: COUNTS };
const ON = { ...OFF, agent_write: "on" };

describe("AgentPanel", () => {
  it("shows the switch off, turns it on and then offers the order", async () => {
    serve({
      "explain_agents.settings_get": () => answer(OFF),
      "explain_agents.settings_set": () => answer(ON),
    });
    render(() => <AgentPanel project={1} />);
    const toggle = await screen.findByRole("switch");
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    expect(screen.queryByRole("button", { name: /Copy order/ })).toBeNull();
    expect(screen.getByText(/5 without explanation, 2 outdated, 1 current/)).toBeTruthy();
    fireEvent.click(toggle);
    expect(await screen.findByRole("button", { name: /Copy order/ })).toBeTruthy();
    expect(bodyOf("explain_agents.settings_set")).toEqual({ project: 1, agent_write: "on" });
  });

  it("asks for a scan first while there is no snapshot", async () => {
    serve({ "explain_agents.settings_get": () => answer({ ...OFF, counts: null }) });
    render(() => <AgentPanel project={1} />);
    expect(await screen.findByText(/Scan the project first/)).toBeTruthy();
  });

  it("says so when the setting cannot be read", async () => {
    serve({ "explain_agents.settings_get": () => answer({ code: "PRJ-201" }, 404) });
    render(() => <AgentPanel project={1} />);
    expect(await screen.findByRole("alert")).toBeTruthy();
  });
});
