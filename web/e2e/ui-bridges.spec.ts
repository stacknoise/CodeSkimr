// The screen "Bridges" shows the rules that link symbols over the borders of languages and what
// they link (ADR 0126). Runs after the other screens on purpose: the worker shares one server (see
// projects.spec.ts). `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/bridges/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import {
  addScannedProject,
  expect,
  keepLaunchFile,
  listedProject,
  SCAN_MS,
  shot,
  showTab,
  submitFolder,
  test,
  type Harness,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/bridges");
const SHOTS_CHANGE = path.resolve(import.meta.dirname, "../../docs/screenshots/change");
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = [
  "namespace Orders;",
  "public class OrdersController { public int Get(int id) { return id; } }",
  "",
].join("\n");
const CLIENT = "export function getOrder(id: number): number { return id; }\n";
const RULES = [
  "[[bridges.rule]]",
  'name = "orders"',
  'kind = "route"',
  'contract = "GET /api/orders/{id}"',
  "[bridges.rule.provider]",
  'language = "csharp"',
  'symbols = ["Orders.OrdersController.Get"]',
  "[bridges.rule.consumer]",
  'language = "typescript"',
  'paths = ["client.ts"]',
  "",
].join("\n");

for (const theme of THEMES) {
  test(`shows a rule with its links and the links table (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
    await page.setViewportSize({ width: 1440, height: 900 });
    const row = await addScannedProject(page, harness as Harness, `bridges${theme}`, SOURCE, {
      ".codeskimr.toml": RULES,
      "client.ts": CLIENT,
    });
    await row.click({ position: { x: 4, y: 4 } });
    await page.getByRole("link", { name: "Bridges", exact: true }).click();
    await expect(page.getByText("GET /api/orders/{id}")).toBeVisible();
    await expect(page.getByRole("button", { name: "Change" })).toBeVisible();
    await shot(page, SHOTS, `bridges-${theme}`, info);
    await page.getByRole("tab", { name: /Links/ }).click();
    await expect(page.getByRole("columnheader", { name: /Consumer path/ })).toBeVisible();
    await page.getByRole("tab", { name: /Rules/ }).click();
    await page.getByRole("button", { name: "Change" }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
    await shot(page, SHOTS, `bridges-dialog-${theme}`, info);
  });
}

for (const theme of THEMES) {
  test(`lists the consumers over a bridge under the hits of the usages (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
    await page.setViewportSize({ width: 1440, height: 900 });
    const row = await addScannedProject(page, harness as Harness, `bridgeuse${theme}`, SOURCE, {
      ".codeskimr.toml": RULES,
      "client.ts": CLIENT,
    });
    await row.click({ position: { x: 4, y: 4 } });
    await page.getByRole("link", { name: "Bridges", exact: true }).click();
    await page.getByRole("tab", { name: /Links/ }).click();
    await page.getByRole("button", { name: "Get", exact: true }).first().click();
    await page.getByRole("treeitem", { name: /Get public int/ }).click();
    await page.keyboard.press("u");
    await expect(page.getByText(/^Via bridge \d+/)).toBeVisible({ timeout: SCAN_MS });
    const hits = page.getByRole("region", { name: "Hits" });
    await expect(hits.getByText("orders · GET /api/orders/{id}").first()).toBeVisible();
    await expect(hits.getByText("declared", { exact: true }).first()).toBeVisible();
    await expect(hits.getByRole("button", { name: "getOrder" }).first()).toBeVisible();
    await shot(page, SHOTS, `usages-bridge-${theme}`, info);
  });
}

const BEFORE = `${SOURCE.trimEnd()}\n`;
const AFTER = BEFORE.replace("public int Get(int id)", "public long Get(int id)");

for (const theme of THEMES) {
  test(`names the open places over a bridge in the view Change (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
    await page.setViewportSize({ width: 1440, height: 900 });
    const name = `bridgechange${theme}`;
    const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
    mkdirSync(folder);
    writeFileSync(path.join(folder, `${name}.cs`), BEFORE);
    writeFileSync(path.join(folder, ".codeskimr.toml"), RULES);
    writeFileSync(path.join(folder, "client.ts"), CLIENT);
    const { copy } = keepLaunchFile(await (harness as Harness).launchFile());
    await page.goto(`file://${copy}`);
    await submitFolder(page, folder);
    const row = await listedProject(page, name);
    writeFileSync(path.join(folder, `${name}.cs`), AFTER);
    await row.click({ position: { x: 4, y: 4 } });
    await showTab(page, "Scan");
    await page.getByRole("button", { name: "Scan again" }).click();
    await expect(
      page.getByRole("button", { name: "Compare with current", disabled: false }),
    ).toBeVisible({ timeout: SCAN_MS });
    await page.getByRole("link", { name: "Change", exact: true }).click();
    const table = page.getByRole("grid", { name: "Symbols the change touches" });
    await expect(table.getByText(/open via bridge/)).toBeVisible({ timeout: SCAN_MS });
    await expect(page.getByText(/^Via bridge: \d+/)).toBeVisible();
    await expect(page.getByRole("button", { name: "getOrder" }).first()).toBeVisible();
    await shot(page, SHOTS_CHANGE, `change-bridge-${theme}`, info);
  });
}
