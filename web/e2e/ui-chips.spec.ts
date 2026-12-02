// Chips (pills) in a table whose columns were narrowed are cut at the edge of their column and
// never run into the next one (issue: chips over the column border). Uses the table of the screen
// "Change", which holds a chip in its first and its last column.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/chips/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import {
  columnGrip,
  dragColumn,
  expect,
  inEachTheme,
  keepLaunchFile,
  listedProject,
  rescanForCompare,
  SCAN_MS,
  shot,
  submitFolder,
  type Harness,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/chips");
const BEFORE = [
  "namespace Shop.Pricing;",
  "public class Price { public decimal Round(decimal value) { return value; } }",
  "public class Legacy { public decimal Calculate() { return 1; } }",
  "",
].join("\n");
const AFTER = [
  "namespace Shop.Pricing;",
  "public class Price { public double Round(decimal value) { return 1; } }",
  "public class Discount { public decimal Apply() { return 1; } }",
  "",
].join("\n");

/** Adds a folder project with two scans, so that the screen "Change" has rows with chips. */
async function addTwiceScanned(page: Page, harness: Harness, name: string): Promise<void> {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  writeFileSync(path.join(folder, `${name}.cs`), BEFORE);
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  const row = await listedProject(page, name);
  writeFileSync(path.join(folder, `${name}.cs`), AFTER);
  await row.click({ position: { x: 4, y: 4 } });
  await rescanForCompare(page);
}

/** How far the right edge of the widest chip of a cell reaches beyond the right edge of the cell. */
const overhang = (cell: Locator) =>
  cell.evaluate((td) => {
    const edge = td.getBoundingClientRect().right;
    const pills = Array.from(td.querySelectorAll("span"));
    return Math.max(0, ...pills.map((pill) => pill.getBoundingClientRect().right - edge));
  });

inEachTheme("cuts chips at the edge of a narrowed column", async (page, harness, info, theme) => {
  await addTwiceScanned(page, harness, `chips${theme}`);
  await page.getByRole("link", { name: "Change", exact: true }).click();
  const table = page.getByRole("grid", { name: "Symbols the change touches" });
  await expect(table.getByText("Calculate", { exact: true })).toBeVisible({ timeout: SCAN_MS });

  // The first and the last column are narrowed to the least they may get.
  await dragColumn(page, columnGrip(table, "Change"), -300);
  await dragColumn(page, columnGrip(table, "State"), -300);

  const rows = table.locator("tbody tr");
  for (const index of [0, 1, 2]) {
    const cells = rows.nth(index).locator("td");
    for (const cell of [cells.first(), cells.last()]) {
      expect(await overhang(cell)).toBeLessThanOrEqual(1);
    }
  }
  await shot(page, SHOTS, `change-narrow-${theme}`, info);
});
