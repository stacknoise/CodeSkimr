// Every column of the explorer and hit tables can be widened and narrowed at the handle on its right edge.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/columns/.
import path from "node:path";
import type { Page } from "@playwright/test";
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

for (const theme of THEMES) {
  test(`widens columns by dragging in all tables (${theme})`, async ({ page, harness }, info) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
    const row = await addScannedProject(page, harness as Harness, `columns${theme}`, SOURCE);

    // The member table of the explorer.
    await row.click();
    await openInExplorer(page);
    await page.getByText("Demo", { exact: true }).click();
    await page.getByText("Calculator", { exact: true }).click();
    await expect(page.getByText("Members 1")).toBeVisible();
    expect(await drag(page, "Type / signature", 40)).toBeGreaterThan(30);
    await shot(page, SHOTS, `explorer-${theme}`, info);
    await page.getByRole("button", { name: /Add/ }).first().click();

    // The hit list: the place and the certainty column have a handle as well.
    await page.keyboard.press("u");
    await expect(page.getByText("Hits 1")).toBeVisible();
    for (const name of ["Kind", "Used in", "Code", "Place", "Certainty"]) {
      await expect(grip(page, name)).toBeVisible();
    }
    expect(await drag(page, "Place", 30)).toBeGreaterThan(20);
    expect(await drag(page, "Certainty", 60)).toBeGreaterThan(40);
    await shot(page, SHOTS, `usages-${theme}`, info);
  });
}
