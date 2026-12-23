// The screen "MCP log" and the tab "MCP" of the settings (ADR 0131, mock 54): the table of the
// calls of agents with the dialog of a call, the switch and the question before it goes off. The server
// is the real one; the log and the settings are answered by the test, because no agent calls the
// test server. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/mcp-log/.
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, setTheme, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/mcp-log");
const VIEWPORT = { width: 1440, height: 900 };
/** The status bar at the foot of the window. */
const STATUS_BAR = { x: 0, y: VIEWPORT.height - 28, width: VIEWPORT.width, height: 28 };
const THEMES = ["hell", "petrol", "dunkel"];
const NOW = Date.now();
const SOURCE = "namespace Shop;\npublic class Cart {}\n";

const CALLS = [
  {
    id: 3,
    at_ms: NOW - 5_000,
    client: "claude-code 2.1",
    transport: "stdio",
    tool: "find_usages",
    project: 1,
    symbol: "Shop.Cart.Total",
    params: { depth: 2, symbol: "Shop.Cart.Total" },
    duration_ms: 412,
    response_bytes: 18_300,
    result_count: 37,
    snapshot: 12,
    code: null,
    has_answer: false,
  },
  {
    id: 2,
    at_ms: NOW - 60_000,
    client: "cursor 0.4",
    transport: "http",
    tool: "search_symbols",
    project: 1,
    symbol: null,
    params: { query: { chars: 120 } },
    duration_ms: 18,
    response_bytes: 2_048,
    result_count: 8,
    snapshot: 12,
    code: null,
    has_answer: false,
  },
  {
    id: 1,
    at_ms: NOW - 120_000,
    client: "claude-code 2.1",
    transport: "stdio",
    tool: "get_symbol",
    project: null,
    symbol: "Shop.Missing",
    params: null,
    duration_ms: 3,
    response_bytes: 120,
    result_count: null,
    snapshot: null,
    code: "MCP-202",
    has_answer: false,
  },
];

const SETTINGS = {
  schema: 1,
  enabled: true,
  stdio: true,
  http: true,
  level: "params_short",
  answers: "discard",
  levels: ["off", "metadata", "params_short", "params_full"],
  rows: 3,
  bytes: 4_096,
  keep_ms: 604_800_000,
  keep_count: 10_000,
  keep_bytes: 67_108_864,
};

async function fakeLog(page: Page, settings = SETTINGS): Promise<void> {
  await page.route("**/api/v1/commands/mcp_log.list", (route) => {
    // The server filters; the fake answers the switch "Errors only" the same way.
    const errorsOnly = Boolean(route.request().postDataJSON()?.errors_only);
    const calls = errorsOnly ? CALLS.filter((call) => call.code !== null) : CALLS;
    return route.fulfill({
      json: {
        schema: 1,
        calls,
        matching: calls.length,
        clients: ["claude-code 2.1", "cursor 0.4"],
        tools: ["find_usages", "get_symbol", "search_symbols"],
        projects: [1],
      },
    });
  });
  await page.route("**/api/v1/commands/mcp_log.settings", (route) =>
    route.fulfill({ json: settings }),
  );
}

/** Signs in with one scanned project: without a project the program keeps the window "New project"
 * open, and the other screens of the rail stay shut. */
async function signIn(page: Page, harness: Harness, name: string): Promise<void> {
  await addScannedProject(page, harness, name, SOURCE);
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: "ignoreErrors" });
});

for (const theme of THEMES) {
  test.describe(`the MCP log (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`lists the calls and opens the detail of one, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      await fakeLog(page);
      await signIn(page, harness, `mcplog${theme}`);
      await page.getByRole("link", { name: "MCP log", exact: true }).click();
      const table = page.getByRole("table", { name: "Calls through MCP" });
      await expect(table.getByText("find_usages")).toBeVisible();
      await expect(page.getByText("3 of 3 calls")).toBeVisible();
      await expect(table.getByText("MCP-202")).toBeVisible();
      // The symbol of a call without a project leads nowhere and says why.
      const gone = table.getByRole("button", { name: "Shop.Missing" });
      await expect(gone).toBeDisabled();
      await expect(gone).toHaveAttribute("title", /names no project/);
      await page.getByRole("switch", { name: "Errors only" }).check();
      await expect(page.getByText("1 of 1 calls")).toBeVisible();
      await page.getByRole("switch", { name: "Errors only" }).uncheck();
      await table.getByRole("button", { name: "find_usages" }).click();
      const detail = page.getByRole("dialog");
      await expect(detail.getByText(/"depth"/)).toBeVisible();
      await expect(detail.getByRole("button", { name: "Show answer" })).toBeDisabled();
      await shot(page, SHOTS, `ui-mcp-log-${theme}`, info);
    });

    test(`shows the chip of the status bar, on and off, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      await fakeLog(page);
      await signIn(page, harness, `mcpchip${theme}`);
      const on = page.getByRole("contentinfo").getByRole("button", { name: /MCP on/ });
      await expect(on).toBeVisible();
      await page.unroute("**/api/v1/commands/mcp_log.settings");
      await fakeLog(page, { ...SETTINGS, enabled: false });
      const off = page.getByRole("contentinfo").getByRole("button", { name: /MCP off/ });
      await expect(off).toBeVisible({ timeout: 15_000 });
      await shot(page, SHOTS, `ui-mcp-chip-off-${theme}`, info, STATUS_BAR);
      await off.click();
      await expect(page.getByRole("table", { name: "Calls through MCP" })).toBeVisible();
    });

    test(`shows the tab Set up an agent with the note on the project, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      await fakeLog(page);
      await signIn(page, harness, `mcpagent${theme}`);
      await page.getByRole("link", { name: "Settings", exact: true }).click();
      await page.getByRole("tab", { name: "MCP", exact: true }).click();
      await page.getByRole("tab", { name: "Set up an agent", exact: true }).click();
      await expect(
        page.getByText(/must be added to CodeSkimr and scanned once first/),
      ).toBeVisible();
      await shot(page, SHOTS, `ui-mcp-agent-setup-${theme}`, info);
    });

    test(`asks before MCP goes off, ${theme}`, async ({ page, harness }, info) => {
      await setTheme(page, theme);
      await fakeLog(page);
      await signIn(page, harness, `mcpset${theme}`);
      await page.getByRole("link", { name: "Settings", exact: true }).click();
      await page.getByRole("tab", { name: "MCP", exact: true }).click();
      const master = page.getByRole("switch", { name: "MCP is on" });
      await expect(master).toBeChecked();
      // The level of the log is a dropdown in the list; it stands above the button that opens the log.
      const level = await page.getByRole("combobox", { name: "What the log keeps" }).boundingBox();
      const open = await page.getByRole("button", { name: "Open the MCP log" }).boundingBox();
      expect(level && open && level.y + level.height <= open.y).toBe(true);
      await master.click();
      await expect(page.getByRole("alert")).toContainText("Switch MCP off?");
      await expect(master).toBeChecked();
      await shot(page, SHOTS, `ui-mcp-settings-${theme}`, info);
      await page.getByRole("button", { name: "Cancel" }).click();
      await expect(page.getByRole("alert")).toBeHidden();
    });
  });
}
