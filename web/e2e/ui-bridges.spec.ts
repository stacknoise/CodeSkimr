// The screen "Bridges" shows the rules that link symbols over the borders of languages and what
// they link (ADR 0126). Runs after the other screens on purpose: the worker shares one server (see
// projects.spec.ts). `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/bridges/.
import path from "node:path";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/bridges");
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
