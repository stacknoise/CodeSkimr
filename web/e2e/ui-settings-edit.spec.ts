// Changing a number of the configuration in the tab "Parameters" (ADR 0118, mock 45
// variant A): a value is saved in the file of the app, shows its source and can go back to the
// default; a value that is security relevant keeps a grey button with the reason.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/settings-edit/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/settings-edit");
const THEMES = ["hell", "petrol", "dunkel"];
const KEY = "scan.max_workers";
const SOURCE = "namespace Shop;\npublic class Item {}\n";
const LOCKED = "level2.enabled";
const LIST_KEY = "conventions.test_patterns";

/** Opens the tab "Parameters" in `theme`, with one scanned project (named `project`, unique per
 * test, as the projects of earlier tests stay in the list) so the screens are open. */
async function openEffective(
  page: Page,
  harness: Harness,
  name: string,
  project: string,
): Promise<void> {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), name);
  const added = await addScannedProject(page, harness, project, SOURCE);
  await added.click({ position: { x: 4, y: 4 } });
  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: "Parameters" }).click();
}

for (const theme of THEMES) {
  test(`changes a number, shows its source and sets it back (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openEffective(page, harness as Harness, theme, `settings${theme}`);
    const row = page.getByRole("row").filter({ hasText: KEY });
    await expect(row).toBeVisible();
    const locked = page.getByRole("row").filter({ hasText: LOCKED });
    await expect(locked.getByRole("button", { name: "Change" })).toBeDisabled();
    await row.getByRole("button", { name: "Change" }).click();
    const dialog = page.getByRole("dialog", { name: "Change value" });
    await dialog.getByLabel("New value").fill("3");
    await expect(dialog.getByText("Applies from the next scan")).toBeVisible();
    await shot(page, SHOTS, `ui-dialog-${theme}`, info);
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toBeHidden();
    await expect(row.getByText("Saved in the app")).toBeVisible();
    await expect(row.getByRole("cell", { name: "3", exact: true })).toBeVisible();
    await shot(page, SHOTS, `ui-table-${theme}`, info);
    await row.getByRole("button", { name: "Default" }).click();
    await expect(row.getByText("Saved in the app")).toBeHidden();
  });
}

for (const theme of THEMES) {
  test(`edits a list with one entry per line and goes back to the default (${theme})`, async ({
    page,
    harness,
  }, info) => {
    const project = `settingslist${theme}`;
    await openEffective(page, harness as Harness, theme, project);
    const row = page.getByRole("row").filter({ hasText: LIST_KEY });
    await row.getByRole("button", { name: "Change" }).click();
    const dialog = page.getByRole("dialog", { name: "Change value" });
    const field = dialog.getByLabel("New value");
    await expect(dialog.getByText("One entry per line")).toBeVisible();
    const draft = "**/*.cs\n\n**/fixtures/**\n**/*.cs";
    const preview = dialog.getByTestId("list-preview");
    // the preview reads the newest scan; typing again asks again if the scan was a moment late
    await expect(async () => {
      await field.fill(`${draft} `);
      await field.fill(draft);
      await expect(preview.getByText(`${project}.cs`)).toBeVisible({ timeout: 1500 });
    }).toPass();
    await expect(preview.getByText("no file matches")).toBeVisible();
    await shot(page, SHOTS, `ui-list-dialog-${theme}`, info);
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toBeHidden();
    await expect(row.getByText("Saved in the app")).toBeVisible();
    await expect(row.getByText("**/*.cs, **/fixtures/**")).toBeVisible();
    await shot(page, SHOTS, `ui-list-table-${theme}`, info);
    await row.getByRole("button", { name: "Change" }).click();
    await dialog.getByLabel("New value").fill("[unclosed");
    await expect(dialog.getByTestId("list-preview").getByText("no valid glob")).toBeVisible();
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog.getByRole("alert")).toBeVisible();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await row.getByRole("button", { name: "Default" }).click();
    await expect(row.getByText("Saved in the app")).toBeHidden();
  });
}

for (const theme of THEMES) {
  test(`searches the parameters by a word of the explanation and marks the hits (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openEffective(page, harness as Harness, theme, `settingssearch${theme}`);
    await page.getByLabel("Search parameters …").fill("threads analyse");
    const row = page.getByRole("row").filter({ hasText: KEY });
    await expect(row).toBeVisible();
    await expect(row.locator("mark").first()).toBeVisible();
    await expect(page.getByRole("row").filter({ hasText: LOCKED })).toHaveCount(0);
    await shot(page, SHOTS, `ui-search-${theme}`, info);
  });
}

test("shows the search field of the parameters only on the tab Parameters", async ({
  page,
  harness,
}) => {
  await openEffective(page, harness as Harness, "petrol", "settingssearchtab");
  const field = page.getByLabel("Search parameters …");
  await expect(field).toBeVisible();
  for (const name of ["Appearance", "Analysis", "Access", "MCP", "Info", "Diagnosis"]) {
    await page.getByRole("tab", { name }).click();
    await expect(field).toHaveCount(0);
  }
  await page.getByRole("tab", { name: "Parameters" }).click();
  await expect(field).toBeVisible();
});
