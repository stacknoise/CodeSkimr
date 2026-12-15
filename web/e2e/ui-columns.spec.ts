// Every column of the explorer and hit tables can be widened and narrowed at the handle on its right edge.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/columns/.
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import { longSumSource, openAndCheck } from "./conventions-page";
import {
  addScannedProject,
  columnGrip,
  dragColumn,
  expect,
  shot,
  test,
  type Harness,
  openInExplorer,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/columns");
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = [
  "namespace Demo;",
  "public class Calculator { public int Add(int a, int b) { return a + b; } }",
  "public class Checkout { public int Total(Calculator c) { return c.Add(1, 2); } }",
  "",
].join("\n");

const grip = (page: Page, name: string) => columnGrip(page, name);
const drag = (page: Page, name: string, dx: number) => dragColumn(page, grip(page, name), dx);

/** Opens the member table of the class Calculator in the explorer of a new project. */
async function openMembers(
  page: Page,
  harness: Harness,
  name: string,
  source: string = SOURCE,
): Promise<void> {
  const row = await addScannedProject(page, harness, name, source);
  await row.click();
  await openInExplorer(page);
  await page.getByText("Demo", { exact: true }).click();
  await page.getByText("Calculator", { exact: true }).click();
  await expect(page.getByText("Members 1")).toBeVisible();
}

/** Goes from the member table to the hit list of the member Add. */
async function openHits(page: Page): Promise<void> {
  await page.getByRole("button", { name: /Add/ }).first().click();
  await page.keyboard.press("u");
  await expect(page.getByText("Hits 1")).toBeVisible();
}

for (const theme of THEMES) {
  test(`widens columns by dragging in all tables (${theme})`, async ({ page, harness }, info) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);

    // The member table of the explorer.
    await openMembers(page, harness as Harness, `columns${theme}`);
    expect(await drag(page, "Type / signature", 40)).toBeGreaterThan(30);
    await shot(page, SHOTS, `explorer-${theme}`, info);

    // The hit list: the place and the certainty column have a handle as well.
    await openHits(page);
    for (const name of ["Kind", "Used in", "Code", "Place", "Certainty"]) {
      await expect(grip(page, name)).toBeVisible();
    }
    expect(await drag(page, "Place", 30)).toBeGreaterThan(20);
    expect(await drag(page, "Certainty", 60)).toBeGreaterThan(40);
    await shot(page, SHOTS, `usages-${theme}`, info);
  });
}

/** The widths of all head cells of the row a handle sits in. */
const rowWidths = (page: Page, name: string) =>
  grip(page, name)
    .locator("xpath=../..")
    .evaluate((row) => Array.from(row.children).map((cell) => (cell as HTMLElement).offsetWidth));

/** Drags the handle of `name` right and left and checks that only its own column changes. */
async function onlyOwnColumnMoves(page: Page, name: string) {
  await drag(page, name, 20); // fixes the widths of the table at the first change
  const head = await rowWidths(page, name);
  const own = await grip(page, name)
    .locator("xpath=..")
    .evaluate((cell) => Array.from(cell.parentElement?.children ?? []).indexOf(cell));
  for (const dx of [50, -30]) {
    const grown = await drag(page, name, dx);
    expect(`${name} ${dx} -> ${grown}`).toBe(`${name} ${dx} -> ${dx}`);
    const now = await rowWidths(page, name);
    now.forEach((width, index) => {
      if (index !== own) {
        expect(Math.abs(width - (head[index] ?? 0))).toBeLessThanOrEqual(1);
      }
    });
    head[own] = now[own] ?? 0;
  }
}

test("a handle moves only the column left of it, to the right and to the left", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openMembers(page, harness as Harness, "columnsonly");
  await onlyOwnColumnMoves(page, "Type / signature");
  await openHits(page);
  await onlyOwnColumnMoves(page, "Place");
  await onlyOwnColumnMoves(page, "Certainty");
});

test("Enter on the handle of the hit list fits its column to the longest code line", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const long = `return c.Add(1, 2) + ${Array.from({ length: 12 }, (_, i) => 1000 + i).join(" + ")};`;
  const source = SOURCE.replace("return c.Add(1, 2);", long);
  await openMembers(page, harness as Harness, "columnsfit", source);
  await openHits(page);
  const handle = grip(page, "Code");
  const before = await handle
    .locator("xpath=..")
    .evaluate((cell) => (cell as HTMLElement).offsetWidth);
  await handle.focus();
  await page.keyboard.press("Enter");
  const after = await handle
    .locator("xpath=..")
    .evaluate((cell) => (cell as HTMLElement).offsetWidth);
  expect(after).toBeGreaterThan(before);
  // The long line shows whole now: the cell of the column in the first row does not cut it.
  const index = await handle
    .locator("xpath=..")
    .evaluate((cell) => Array.from(cell.parentElement?.children ?? []).indexOf(cell));
  const cell = page
    .locator("[data-hit-row]")
    .first()
    .locator(`xpath=./*[${index + 1}]`);
  const sizes = await cell.evaluate((el) => ({ content: el.scrollWidth, box: el.clientWidth }));
  // The cell was found (a wrong locator would measure nothing) and shows its content whole.
  expect(sizes.content).toBeGreaterThan(100);
  expect(sizes.content - sizes.box).toBeLessThanOrEqual(1);
});

/** The note of an entry that is far longer than the 28rem a cell may start with. */
const LONG_NOTE = "Known and accepted until the module is rewritten, ".repeat(6);
/** The place of the note among the cells of an entry row. */
const NOTE_CELL = 5;
/** How far a width may differ between two measurements (rounding of the layout). */
const WIDTH_TOLERANCE_PX = 1;

/** The widths of the entries table, of its box and of the cell with the icon button of the first row. */
async function entryWidths(table: Locator) {
  return table.evaluate((el) => {
    const cell = (el.querySelector("tbody button") as HTMLElement).parentElement as HTMLElement;
    return {
      table: el.getBoundingClientRect().width,
      box: (el.parentElement as HTMLElement).clientWidth,
      dialog: (el.closest("[role=dialog]") as HTMLElement).getBoundingClientRect().width,
      cell: cell.getBoundingClientRect().width,
    };
  });
}

test("a long reason keeps the box in the dialog and the icon column at its width", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openAndCheck(page, harness as Harness, "columnscap", ["hell", longSumSource(50)]);
  await page.getByRole("button", { name: /Update baseline/ }).click();
  const dialog = page.getByRole("dialog", { name: "Update baseline" });
  await dialog.getByRole("button", { name: "Write baseline" }).click();
  await expect(dialog).toBeHidden();
  await page.getByRole("button", { name: /View entries/ }).click();
  const entries = page.getByRole("dialog", { name: "View and edit the baseline" });
  const table = entries.getByRole("table");
  await entries.getByRole("button", { name: "Remove entry" }).first().waitFor();
  const before = await entryWidths(table);
  // The note of a new entry is empty and has no size to click, so the event goes to it directly.
  const note = entries.locator("tbody tr").first().locator("td").nth(NOTE_CELL).locator("span");
  await note.dispatchEvent("dblclick");
  const field = entries.getByRole("textbox").first();
  await field.fill(LONG_NOTE);
  await field.press("Enter");
  await expect(entries.getByText(LONG_NOTE.trim())).toBeVisible();
  const after = await entryWidths(table);
  // With the column "Path" the table may be wider than its box; the box then scrolls sideways. The
  // long reason must not push the box out of the dialog.
  expect(after.table).toBeGreaterThan(0);
  expect(after.box).toBeLessThanOrEqual(after.dialog);
  // The icon column does not grow with the reason: the free room goes to the text, not to the column of the button.
  expect(after.cell).toBeLessThanOrEqual(before.cell + WIDTH_TOLERANCE_PX);
});
