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
    const link = page.getByRole("link", { name: "Patterns in the project", exact: true });
    await expect(link).not.toHaveAttribute("aria-disabled", "true", { timeout: SCAN_MS });
    await link.click();
    await expect(
      page.getByRole("heading", { name: "Patterns in the project", level: 1 }),
    ).toBeVisible();
    const table = page.getByRole("table");
    await expect(table).toContainText("EventBus");
    await expect(table).toContainText("MilkDecorator");
    await expect(table).toContainText("experimental");
    // The filter is the shared dropdown of the program (shared/ui/Select.tsx: 32 px high, 13 px text, 1 px border).
    const filter = page.getByRole("combobox", { name: /Pattern/ });
    await expect(filter).toHaveCSS("height", "32px");
    await expect(filter).toHaveCSS("font-size", "13px");
    await expect(filter).toHaveCSS("border-top-width", "1px");
    await table.getByRole("button", { name: "Observer" }).first().click();
    const roles = page.getByRole("complementary", { name: "Roles in this place" });
    await expect(roles).toContainText("OrderObserver");
    // Like the side panel of the explorer: a column over the full height, with a border at its left
    // and the roles as label and value in rows.
    const box = await roles.boundingBox();
    expect(box?.height ?? 0).toBeGreaterThan(700);
    await expect(roles).toHaveCSS("border-left-width", "1px");
    await expect(roles.locator("dt").first()).toBeVisible();
    await shot(page, SHOTS, `ui-patterns-places-${theme}`, info);
    await table.getByRole("button", { name: "MilkDecorator", exact: true }).click();
    await expect(page).toHaveURL(/explorer/);
    await expect(page.getByRole("alert")).toHaveCount(0);
  },
);
