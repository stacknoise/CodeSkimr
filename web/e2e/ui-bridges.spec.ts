// The screen "Bridges" shows the rules that link symbols over the borders of languages and what
// they link (ADR 0126). Runs after the other screens on purpose: the worker shares one server (see
// projects.spec.ts). `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/bridges/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Page } from "@playwright/test";
import {
  addScannedProject,
  expect,
  inEachTheme,
  keepLaunchFile,
  listedProject,
  rescanForCompare,
  SCAN_MS,
  shot,
  submitFolder,
  test,
  type Harness,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/bridges");
const SHOTS_CHANGE = path.resolve(import.meta.dirname, "../../docs/screenshots/change");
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

const FILES = { ".codeskimr.toml": RULES, "client.ts": CLIENT };

/** Adds the demo project with the bridge rule, scans it and opens its page. */
async function openBridgeProject(page: Page, harness: Harness, name: string): Promise<void> {
  const row = await addScannedProject(page, harness, name, SOURCE, FILES);
  await row.click({ position: { x: 4, y: 4 } });
}

inEachTheme(
  "shows a rule with its links and the links table",
  async (page, harness, info, theme) => {
    await openBridgeProject(page, harness, `bridges${theme}`);
    await page.getByRole("link", { name: "Bridges", exact: true }).click();
    await expect(page.getByText("GET /api/orders/{id}")).toBeVisible();
    await expect(page.getByRole("button", { name: "Change" })).toBeVisible();
    await shot(page, SHOTS, `bridges-${theme}`, info);
    await page.getByRole("tab", { name: /Links/ }).click();
    await expect(page.getByRole("columnheader", { name: /Consumer file/ })).toBeVisible();
    await page.getByRole("tab", { name: /Rules/ }).click();
    await page.getByRole("button", { name: "Change" }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
    await shot(page, SHOTS, `bridges-dialog-${theme}`, info);
  },
);

inEachTheme(
  "lists the consumers over a bridge under the hits of the usages",
  async (page, harness, info, theme) => {
    await openBridgeProject(page, harness, `bridgeuse${theme}`);
    await page.getByRole("link", { name: "Bridges", exact: true }).click();
    await page.getByRole("tab", { name: /Links/ }).click();
    await page.getByRole("button", { name: "Get", exact: true }).first().click();
    // The signature is the description of the row, no longer part of its name.
    await page
      .locator('[role="treeitem"][aria-description^="public int"]')
      .filter({ hasText: /\bGet\b/ })
      .first()
      .click();
    await page.keyboard.press("u");
    await expect(page.getByText(/^Via bridge \d+/)).toBeVisible({ timeout: SCAN_MS });
    const hits = page.getByRole("region", { name: "Hits" });
    await expect(hits.getByText("orders · GET /api/orders/{id}").first()).toBeVisible();
    await expect(hits.getByText("declared", { exact: true }).first()).toBeVisible();
    await expect(hits.getByRole("button", { name: "getOrder" }).first()).toBeVisible();
    await shot(page, SHOTS, `usages-bridge-${theme}`, info);
  },
);

/** Writes the project folder with the rule and the client, adds it and scans it twice: the second
 * time with the new signature of `Get`. */
async function addChangedProject(page: Page, harness: Harness, name: string): Promise<void> {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  const write = (file: string, text: string) => writeFileSync(path.join(folder, file), text);
  Object.entries(FILES).forEach(([file, text]) => write(file, text));
  write(`${name}.cs`, SOURCE);
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  const row = await listedProject(page, name);
  write(`${name}.cs`, SOURCE.replace("public int Get(int id)", "public long Get(int id)"));
  await row.click({ position: { x: 4, y: 4 } });
  await rescanForCompare(page);
}

inEachTheme(
  "names the open places over a bridge in the view Change",
  async (page, harness, info, theme) => {
    await addChangedProject(page, harness, `bridgechange${theme}`);
    await page.getByRole("link", { name: "Change", exact: true }).click();
    const table = page.getByRole("grid", { name: "Symbols the change touches" });
    await expect(table.getByText(/open via bridge/)).toBeVisible({ timeout: SCAN_MS });
    await expect(page.getByText(/^Via bridge: \d+/)).toBeVisible();
    await expect(page.getByRole("button", { name: "getOrder" }).first()).toBeVisible();
    await shot(page, SHOTS_CHANGE, `change-bridge-${theme}`, info);
  },
);
