// The tab "Patterns in the project" of the page "Design patterns" (ADR 0152, mock 69 D): a scanned
// folder with an observer and a decorator (invented code) shows its places in a table, the roles of
// a picked place and a symbol that opens in the explorer. The server is the real one.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/patterns/ (`ui-patterns-places-*.png`).
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { expect, inEachTheme, keepLaunchFile, SCAN_MS, shot, submitFolder } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/patterns");
const OBSERVER =
  "export interface OrderObserver {\n  update(event: string): void;\n}\n\nexport class MailObserver implements OrderObserver {\n  update(event: string): void {}\n}\n\nexport class AuditObserver implements OrderObserver {\n  update(event: string): void {}\n}\n\nexport class EventBus {\n  private observers: OrderObserver[] = [];\n  subscribe(observer: OrderObserver): void {\n    this.observers.push(observer);\n  }\n}\n";
const DECORATOR =
  "export interface Coffee {\n  cost(): number;\n}\n\nexport class MilkDecorator implements Coffee {\n  constructor(private inner: Coffee) {}\n  cost(): number {\n    return this.inner.cost();\n  }\n}\n";

inEachTheme(
  "lists the places of the patterns of a scanned folder",
  async (page, harness, info, theme) => {
    const folder = path.join(
      mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")),
      `patterns${theme}`,
    );
    mkdirSync(folder);
    writeFileSync(path.join(folder, "bus.ts"), OBSERVER);
    writeFileSync(path.join(folder, "coffee.ts"), DECORATOR);
    const { copy } = keepLaunchFile(await harness.launchFile());
    await page.goto(`file://${copy}`);
    await submitFolder(page, folder);
    await page.getByRole("link", { name: "Design patterns", exact: true }).click();
    const tab = page.getByRole("tab", { name: "Patterns in the project" });
    await expect(tab).not.toHaveAttribute("aria-disabled", "true", { timeout: SCAN_MS });
    await tab.click();
    const table = page.getByRole("table");
    await expect(table).toContainText("EventBus");
    await expect(table).toContainText("MilkDecorator");
    await expect(table).toContainText("certain");
    await table.getByRole("button", { name: "Observer" }).first().click();
    await expect(page.getByRole("complementary", { name: "Roles in this place" })).toContainText(
      "OrderObserver",
    );
    await shot(page, SHOTS, `ui-patterns-places-${theme}`, info);
    await table.getByRole("button", { name: "MilkDecorator", exact: true }).click();
    await expect(page).toHaveURL(/explorer/);
    await expect(page.getByRole("alert")).toHaveCount(0);
  },
);
