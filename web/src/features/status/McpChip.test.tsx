import { render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { MCP_LOG_ROUTE } from "../../app/consts";
import { currentPath, navigate } from "../../app/router";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, serve, useServerSession } from "../../tests/commands";
import { loadMcpSettings, resetMcpLog } from "../mcplog/store";
import { McpChip } from "./McpChip";

useServerSession();

async function shown(switches: { enabled: boolean; stdio: boolean; http: boolean }) {
  serve({ "mcp_log.settings": () => answer({ schema: 1, level: "params_short", ...switches }) });
  await loadMcpSettings();
  return render(() => <McpChip />);
}

describe("McpChip", () => {
  beforeEach(() => {
    setLanguage("en");
    resetMcpLog();
    navigate("/");
  });

  it("stays away until the server has told the switch", () => {
    render(() => <McpChip />);
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("says MCP is on and opens the MCP log", async () => {
    await shown({ enabled: true, stdio: true, http: false });
    const chip = screen.getByRole("button", { name: /MCP on/ });
    chip.click();
    expect(currentPath()).toBe(MCP_LOG_ROUTE.path);
  });

  it("says MCP is off when the main switch is off", async () => {
    await shown({ enabled: false, stdio: true, http: true });
    expect(screen.getByRole("button", { name: /MCP off/ })).toBeInTheDocument();
  });

  it("says MCP is off when both ways are off", async () => {
    await shown({ enabled: true, stdio: false, http: false });
    expect(screen.getByRole("button", { name: /MCP off/ })).toBeInTheDocument();
  });
});
