// Chips (pills) in a table whose columns were narrowed are cut at the edge of their column and
// never run into the next one (issue: chips over the column border). Uses the table of the screen
// "Change", which holds a chip in its first and its last column.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/chips/.
import path from "node:path";
import type { Locator } from "@playwright/test";
import {
  addTwoScans,
  columnGrip,
  dragColumn,
  expect,
  inEachTheme,
  SCAN_MS,
  shot,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/chips");
const BEFORE =
  "public class Cart { public int Count() { return 1; } public int Old() { return 0; } }";
const AFTER =
  "public class Cart { public long Count() { return 1; } public int Fresh() { return 0; } }";

/** How far the right edge of the widest chip of a cell reaches beyond the right edge of the cell. */
const overhang = (cell: Locator) =>
  cell.evaluate((td) => {
    const edge = td.getBoundingClientRect().right;
    const pills = Array.from(td.querySelectorAll("span"));
    return Math.max(0, ...pills.map((pill) => pill.getBoundingClientRect().right - edge));
  });

inEachTheme("cuts chips at the edge of a narrowed column", async (page, harness, info, theme) => {
  await addTwoScans(page, harness, `chips${theme}`, { before: BEFORE, after: AFTER });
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
