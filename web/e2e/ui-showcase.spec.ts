// The pictures of the manual that show a project at work: the explorer, the quick search, the
// usages, the dependencies, the project page and the statistics. They are taken on the showcase
// project (a fixed part of CodeSkimr's own source, see showcase.ts), so that every list and every
// diagram is well filled. The checks of the layout against the mocks stay in ui-visual.spec.ts.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/visual/ and to docs/screenshots/.
import path from "node:path";
import type { Page } from "@playwright/test";
import { expect, inEachTheme, SCAN_MS, shot, showTab, startScan, test } from "./fixtures";
import { openShowcase, openShowcaseList, openSymbol, startWithoutProjects } from "./showcase";

const ROOT = path.resolve(import.meta.dirname, "../..");
const VISUAL = path.join(ROOT, "docs/screenshots/visual");
const SHOTS = path.join(ROOT, "docs/screenshots");
const LINE = path.join(ROOT, "docs/screenshots/explorer-line");

/** The type whose page the pictures show: a result of a comparison, used all over the code. */
const SHOWN_TYPE = "Comparison";

/** The name of a function in a hit list (the heads of the columns start with a capital letter). */
const IDENTIFIER = /^[a-z_][a-z_0-9]*$/;

test("starts the screens without the projects of earlier tests", async ({ harness }) => {
  await startWithoutProjects(harness);
});

inEachTheme("shows the explorer with a type and its source", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await openSymbol(page, SHOWN_TYPE, SHOWN_TYPE);
  await shot(page, VISUAL, `explorer-${theme}`, info);
});

inEachTheme("shows the quick search with its preview", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await expect(page.getByText("Reading the structure")).toBeHidden({ timeout: SCAN_MS });
  await page.keyboard.press("Control+Shift+k");
  await page.getByRole("dialog").getByRole("combobox").fill(SHOWN_TYPE);
  await expect(page.getByRole("option").first()).toBeVisible({ timeout: SCAN_MS });
  await shot(page, VISUAL, `search-${theme}`, info);
});

inEachTheme("shows the usages of a type", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await openSymbol(page, SHOWN_TYPE, SHOWN_TYPE);
  await page.keyboard.press("u");
  await expect(page.getByRole("region", { name: "Usage graph" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Hits" })).toBeVisible({ timeout: SCAN_MS });
  await shot(page, VISUAL, `usages-${theme}`, info);
});

inEachTheme(
  "marks the line of a hit after a jump from the usages",
  async (page, harness, info, theme) => {
    await openShowcase(page, harness);
    await openSymbol(page, SHOWN_TYPE, SHOWN_TYPE);
    await page.keyboard.press("u");
    // The name of the caller in the first column of a hit leads to the explorer, to the line of the hit.
    await page
      .getByRole("region", { name: "Hits" })
      .getByRole("button", { name: IDENTIFIER })
      .first()
      .click();
    const band = page.locator("div[class*=mark]");
    await expect(band).toHaveCount(1);
    await expect(band).toBeVisible();
    await shot(page, LINE, `line-band-${theme}`, info);
  },
);

inEachTheme("shows the dependencies of a layer", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await page.getByRole("link", { name: "Dependencies" }).click();
  await page.getByRole("button", { name: "domain" }).first().click();
  await expect(page.getByRole("heading", { name: "domain" }).first()).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, VISUAL, `graph-${theme}`, info);
});

inEachTheme("shows the project page with its scan", async (page, harness, info, theme) => {
  const row = await openShowcaseList(page, harness);
  await row.click();
  await shot(page, VISUAL, `projects-${theme}`, info);
  await showTab(page, "Scan");
  await startScan(page, /^Full scan/);
  await expect(page.getByRole("heading", { name: "Scan finished" })).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, VISUAL, `scan-${theme}`, info);
});

inEachTheme("shows the statistics", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await page.getByRole("link", { name: "Statistics" }).click();
  await expect(page.getByRole("heading", { name: "Most used" })).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `stats-${theme}`, info);
  await page.getByRole("tab", { name: "Complexity" }).click();
  await expect(page.getByRole("img", { name: /How complex/ })).toBeVisible();
  await shot(page, SHOTS, `stats-complexity-${theme}`, info);
});
