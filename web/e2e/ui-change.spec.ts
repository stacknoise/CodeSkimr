// The screen "Change" compares two scans and shows what the difference hits (ADR 0097, mocks 29
// and erw-auswirkung), and the tab "Scan" offers "Compare with current" (mock 28 a). Keyboard paths
// of blueprint 15.4: the arrow keys of the tab list, the arrow keys of the table, the buttons.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/change/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Page, TestInfo } from "@playwright/test";
import {
  addTwoScans,
  expect,
  inEachTheme,
  keepLaunchFile,
  columnGrip,
  dragColumn,
  listedProject,
  rescanForCompare,
  SCAN_MS,
  shot,
  showTab,
  startScan,
  submitFolder,
  test,
  type Harness,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/change");
const HISTORY_SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/scan-history");
const BEFORE = [
  "namespace Shop.Pricing;",
  "public class Price { public decimal Round(decimal value) { return value; } }",
  "public class Legacy { public decimal Calculate() { return 1; } }",
  "namespace Shop.Checkout;",
  "public class Flow { public decimal Total(Shop.Pricing.Price price) { return price.Round(1); } }",
  "",
].join("\n");
const AFTER = [
  "namespace Shop.Pricing;",
  "public class Price { public double Round(decimal value) { return 1; } }",
  "public class Discount { public decimal Apply() { return 1; } }",
  "namespace Shop.Checkout;",
  "public class Flow { public decimal Total(Shop.Pricing.Price price) { return price.Round(1); } }",
  "",
].join("\n");

/** Adds a folder project with two scans: the first of BEFORE, the second of AFTER. */
const addTwiceScanned = (
  page: Page,
  harness: Harness,
  name: string,
  sources: { before: string; after: string } = { before: BEFORE, after: AFTER },
) => addTwoScans(page, harness, name, sources);

inEachTheme(
  "compares the last two scans and lists what the change hits",
  async (page, harness, info, theme) => {
    await addTwiceScanned(page, harness, `change${theme}`);
    await page.getByRole("region", { name: "Stored snapshots" }).scrollIntoViewIfNeeded();
    await shot(page, HISTORY_SHOTS, `history-${theme}`, info);
    await page.getByRole("link", { name: "Change", exact: true }).click();

    const table = page.getByRole("grid", { name: "Symbols the change touches" });
    await expect(table.getByText("Calculate", { exact: true })).toBeVisible({
      timeout: SCAN_MS,
    });
    await expect(table.getByText("Apply", { exact: true })).toBeVisible();
    // The signature has the syntax colours of its language (code.highlight): a keyword is a span.
    await expect(
      page
        .getByRole("region", { name: "Usages of the selected symbol" })
        .locator("code span")
        .first(),
    ).toBeVisible();
    await shot(page, SHOTS, `impact-${theme}`, info);

    // The button puts the text of `codeskimr change --markdown` on the clipboard.
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await page.getByRole("button", { name: "Copy as Markdown" }).click();
    await expect(page.getByRole("button", { name: "Copied" })).toBeVisible();
    const copied = await page.evaluate(() => navigator.clipboard.readText());
    expect(copied).toContain("<!-- codeskimr-change -->");
    expect(copied).toContain("Shop.Checkout.Flow.Total");

    // Keyboard: the arrow keys of the table select a symbol, the arrow keys of the tab list switch
    // the view.
    await table.focus();
    // The symbol with open places is selected first; the arrow keys move to the removed ones.
    const detail = page.getByRole("region", { name: "Usages of the selected symbol" });
    await expect(detail).toContainText("Changed signature");
    await page.keyboard.press("ArrowUp");
    await expect(detail).toContainText("Removed symbol");
    await page.getByRole("tab", { name: "Impact" }).focus();
    await page.keyboard.press("ArrowRight");
    await expect(page.getByRole("tab", { name: "Comparison", selected: true })).toBeVisible();
    await expect(page.getByLabel("Base (before)")).toBeVisible();
    await expect(page.locator("td code span").first()).toBeVisible();
    await shot(page, SHOTS, `compare-${theme}`, info);
  },
);

test("a usage of the list shows its line in the explorer, marked and in view", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await addTwiceScanned(page, harness, "changeline");
  await page.getByRole("link", { name: "Change", exact: true }).click();
  const detail = page.getByRole("region", { name: "Usages of the selected symbol" });
  await expect(detail).toContainText("Changed signature", { timeout: SCAN_MS });
  // The usage sits on line 5 of its file: its holder opens the explorer at that line.
  const usage = detail
    .locator("div[class*=usage]", { has: page.getByText("5", { exact: true }) })
    .first();
  await usage.getByRole("button", { name: "Total" }).click();
  await expect(page.getByRole("tree")).toBeVisible();
  await expect(page.locator("div[class*=mark]")).toBeInViewport();
});

test("'Compare with current' of the tab Scan opens the view Comparison with that scan as base", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await addTwiceScanned(page, harness, "changebutton");
  const button = page.getByRole("button", { name: "Compare with current", disabled: false });
  await button.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("tab", { name: "Comparison", selected: true })).toBeVisible();
  await expect(page.getByLabel("Target (after)")).toContainText("Current snapshot (");
});

/** The rows of the list of stored snapshots: a snapshot is a row with the button "Compare with
 * current"; an open snapshot has a row of details under it. */
function snapshotRows(page: Page) {
  return page
    .getByRole("region", { name: "Stored snapshots" })
    .locator("tbody tr")
    .filter({ has: page.getByRole("button", { name: "Compare with current" }) });
}

/** The rows of the list of recent scans: one row for every scan, also one that found nothing
 * changed. */
function recentRows(page: Page) {
  return page.getByRole("region", { name: "Recent scans" }).locator("tbody tr");
}

test("every scan is a row of the last scans, a scan without changes adds no snapshot, and Change says nothing changed", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await addTwiceScanned(page, harness, "changesame");
  // A snapshot is a row with the button "Compare with current"; an open snapshot has a row of
  // details under it. The two scans wrote one snapshot each.
  const snapshots = snapshotRows(page);
  await expect(snapshots).toHaveCount(2);
  await expect(recentRows(page)).toHaveCount(2);
  // Every snapshot is shut at first, also the newest: no list of steps is shown until it is opened.
  const list = page.getByRole("region", { name: "Stored snapshots" });
  await expect(list.getByText("Time per step of saving")).toHaveCount(0);
  await expect(list.getByRole("button", { name: "Hide the steps of saving" })).toHaveCount(0);
  for (const row of await snapshots.all()) {
    await expect(row.locator("button[aria-expanded]")).toHaveCount(1);
  }
  // Two scans in a row that find every file as it was: each one is a row of the last scans with 0
  // changed and confirms the newest snapshot; no snapshot is added.
  for (const count of [3, 4]) {
    await startScan(page);
    await expect(recentRows(page)).toHaveCount(count, { timeout: SCAN_MS });
  }
  await expect(snapshots).toHaveCount(2);
  for (const row of [recentRows(page).first(), recentRows(page).nth(1)]) {
    await expect(row.locator("td").nth(3)).toHaveText("0");
    await expect(row.locator("td").nth(4)).toContainText("Confirmed snapshot");
  }
  // The newest scan against the one before it: the same content, so the answer is "nothing changed".
  await page.getByRole("link", { name: "Change", exact: true }).click();
  await expect(page.getByText(/Nothing changed: both snapshots have the same content/)).toBeVisible(
    {
      timeout: SCAN_MS,
    },
  );
});

test("a project keeps the number of scans it was set to, at once, and the next scan deletes the rest", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await addTwiceScanned(page, harness, "keepone");
  const rows = snapshotRows(page);
  await expect(rows).toHaveCount(2);
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  const dialog = page.getByRole("dialog");
  const card = dialog.getByRole("region", { name: "Kept snapshots" });
  const kept = card.getByRole("group", { name: "Keep this many snapshots" });
  await kept.getByRole("spinbutton").fill("1");
  await kept.getByRole("button", { name: "Save", exact: true }).click();
  await expect(card.getByText("1 older snapshot is deleted by the next scan.")).toBeVisible();
  await expect(card.getByText(/Number of this project/)).toBeVisible();
  // The warning stays on the tab when the window is closed.
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await expect(page.getByText("1 older snapshot is deleted by the next scan.")).toBeVisible();
  await expect(rows).toHaveCount(2);
  await startScan(page);
  // The scan found nothing changed, and it still deleted the first snapshot: what is left is the
  // newest one (1 file changed), confirmed by that scan.
  await expect(rows).toHaveCount(1, { timeout: SCAN_MS });
  await expect(rows.first().locator("td").nth(2)).toHaveText("1");
  await expect(rows.first().locator("td").nth(5)).toHaveText("2");
});

const MANY = 120;
const LONG_PARAMETERS = Array.from({ length: 40 }, (_, index) => `decimal parameter${index}`).join(
  ", ",
);

/** A file with MANY classes; the second state changes the signature of every method, and the
 * method of the first class gets a signature that is far wider than the list. */
function manyClasses(changed: boolean): string {
  const lines = ["namespace Shop.Many;"];
  for (let index = 0; index < MANY; index += 1) {
    const parameters = changed && index === 0 ? LONG_PARAMETERS : "decimal value";
    const result = changed ? "double" : "decimal";
    const visibility = index % 2 === 0 ? "public" : "internal";
    lines.push(
      `${visibility} class Item${String(index).padStart(3, "0")} { public ${result} Run(${parameters}) { return 1; } }`,
    );
  }
  return `${lines.join("\n")}\n`;
}

/** Adds a project with MANY classes in two scans and opens the screen Change on its list. */
async function openManyChange(page: Page, harness: Harness, name: string) {
  await addTwiceScanned(page, harness, name, {
    before: manyClasses(false),
    after: manyClasses(true),
  });
  await page.getByRole("link", { name: "Change", exact: true }).click();
  const grid = page.getByRole("grid", { name: "Symbols the change touches" });
  await expect(grid).toBeVisible({ timeout: SCAN_MS });
  return grid;
}

/** The numbers of the count over the list: "12 of 120" (or "12 of 120 listed (130 in all)"). */
async function counts(page: Page): Promise<{ shown: number; listed: number }> {
  const text =
    (await page
      .getByRole("status")
      .filter({ hasText: / of \d+/ })
      .first()
      .textContent()) ?? "";
  const [shown, listed] = (text.match(/\d+/g) ?? []).map(Number);
  return { shown: shown ?? 0, listed: listed ?? 0 };
}

/** The box with the scrollbar of a list: the parent of the table. */
function scroller(page: Page, role: "grid" | "table", name: string) {
  return page.getByRole(role, { name }).locator("xpath=..");
}

inEachTheme(
  "a long list scrolls in its own box, the page keeps its height, and the filter narrows it",
  async (page, harness, info, theme) => {
    const grid = await openManyChange(page, harness, `changemany${theme}`);

    // The page does not grow: the window holds, the list has its own scrollbar.
    const heights = await page.evaluate(() => ({
      page: document.documentElement.scrollHeight,
      window: window.innerHeight,
      main: document.querySelector("main")?.scrollHeight ?? 0,
      mainBox: document.querySelector("main")?.clientHeight ?? 0,
    }));
    expect(heights.page).toBeLessThanOrEqual(heights.window);
    expect(heights.main).toBeLessThanOrEqual(heights.mainBox);
    const list = scroller(page, "grid", "Symbols the change touches");
    const box = await list.evaluate((el) => ({ all: el.scrollHeight, shown: el.clientHeight }));
    expect(box.all).toBeGreaterThan(box.shown);
    const bottom = (await page.viewportSize())?.height ?? 0;
    expect((await list.boundingBox())?.y ?? bottom).toBeLessThan(bottom);
    expect(
      ((await list.boundingBox())?.y ?? 0) + ((await list.boundingBox())?.height ?? 0),
    ).toBeLessThanOrEqual(bottom);
    await list.evaluate((el) => el.scrollTo(0, el.scrollHeight));
    await expect(grid.locator("tbody tr").last()).toBeInViewport();
    await shot(page, SHOTS, `impact-many-${theme}`, info);

    // The filter row narrows the list; the keyboard reaches it and the count says how many pass.
    const search = page.getByRole("searchbox", { name: "Search by qualified name" });
    await search.focus();
    await page.keyboard.type("Item00");
    const all = (await counts(page)).listed;
    expect(all).toBeGreaterThanOrEqual(MANY);
    await expect.poll(async () => (await counts(page)).shown).toBeLessThan(all);
    const named = (await counts(page)).shown;
    expect(named).toBeGreaterThan(0);
    await page.getByRole("button", { name: "Only public" }).focus();
    await page.keyboard.press("Enter");
    await expect.poll(async () => (await counts(page)).shown).toBeLessThan(named);
    // A press on a head sorts what the filter left; the selected row stays selected.
    const selectedBefore = await grid.locator("tr[aria-selected='true']").textContent();
    await grid.getByRole("button", { name: "Symbol" }).focus();
    await page.keyboard.press("Enter");
    await expect(grid.getByRole("columnheader", { name: /Symbol/ })).toHaveAttribute(
      "aria-sort",
      "ascending",
    );
    expect(await grid.locator("tr[aria-selected='true']").textContent()).toBe(selectedBefore);
    await search.fill("no such symbol");
    await expect(page.getByText("No symbol matches the filter.")).toBeVisible();
    await page.getByRole("button", { name: "Reset filter" }).click();
    await expect.poll(async () => (await counts(page)).shown).toBe(all);

    // The view Comparison: the same filter row, its list scrolls too, and no cell reaches over the
    // edge of the box, not even the very long signature.
    await page.getByRole("tab", { name: "Comparison" }).click();
    const compare = scroller(page, "table", "The symbols of the difference");
    await expect(compare).toBeVisible();
    const sizes = await compare.evaluate((el) => ({
      all: el.scrollHeight,
      shown: el.clientHeight,
    }));
    expect(sizes.all).toBeGreaterThan(sizes.shown);
    const edge = (await compare.boundingBox())?.x ?? 0;
    const right = edge + ((await compare.boundingBox())?.width ?? 0);
    const cells = page.getByRole("table", { name: "The symbols of the difference" }).locator("td");
    for (const cell of await cells.all()) {
      const rect = await cell.boundingBox();
      expect((rect?.x ?? 0) + (rect?.width ?? 0)).toBeLessThanOrEqual(right + 1);
    }
    expect(await compare.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
    await expect(page.getByRole("button", { name: "Only with open places" })).toBeDisabled();
    await search.fill("Item00");
    await expect.poll(async () => (await counts(page)).shown).toBe(named);
    const compareTable = page.getByRole("table", { name: "The symbols of the difference" });
    await compareTable.getByRole("button", { name: "Path" }).click();
    await expect(compareTable.getByRole("columnheader", { name: /Path/ })).toHaveAttribute(
      "aria-sort",
      "ascending",
    );
    await shot(page, SHOTS, `compare-many-${theme}`, info);
  },
);

/** Two states in which one method got a lot more branches and another one lost most of them. */
const METRICS_BEFORE = [
  "namespace Shop.Pricing;",
  "public class Fee { public int Total(int a) { return a; } }",
  "public class Legacy { public int Calculate(int a) { if (a > 1) { return 1; } if (a > 2) { return 2; } if (a > 3) { return 3; } if (a > 4) { return 4; } return a; } }",
  "",
].join("\n");
const METRICS_AFTER = [
  "namespace Shop.Pricing;",
  "public class Fee { public int Total(int a) { if (a > 1) { return 1; } if (a > 2) { return 2; } if (a > 3) { return 3; } if (a > 4) { return 4; } return a; } }",
  "public class Legacy { public int Calculate(int a) { return a; } }",
  "",
].join("\n");

inEachTheme(
  "the view Metrics lists what got worse and what got better and narrows by metric and level",
  async (page, harness, info, theme) => {
    await addTwiceScanned(page, harness, `changemetrics${theme}`, {
      before: METRICS_BEFORE,
      after: METRICS_AFTER,
    });
    await page.getByRole("link", { name: "Change", exact: true }).click();
    await page.getByRole("tab", { name: "Metrics" }).click();
    const worse = page.getByRole("region", { name: "Got worse" });
    const better = page.getByRole("region", { name: "Got better" });
    await expect(worse.getByText("Total", { exact: true }).first()).toBeVisible({
      timeout: SCAN_MS,
    });
    await expect(better.getByText("Calculate", { exact: true }).first()).toBeVisible();
    await shot(page, SHOTS, `metrics-${theme}`, info);

    // The chips narrow both lists to one metric; the keyboard reaches them.
    await page.getByRole("button", { name: "Maintainability" }).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name: "Maintainability" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await page.getByRole("button", { name: "All", exact: true }).click();
    // Another level reads the metrics again; types have complexity too.
    await page.getByLabel("Level").selectOption("type");
    await expect(worse.getByText("Fee", { exact: true }).first()).toBeVisible();
  },
);

test("the button column of the stored snapshots is a column of its own and every handle moves its column", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 2200, height: 900 });
  await addTwiceScanned(page, harness, "changecolumns");
  const region = page.getByRole("region", { name: "Stored snapshots" });
  const grip = columnGrip(region, "Files changed");

  // The last handle, the one in front of the buttons, widens the column "Files changed" and takes it back.
  const head = grip.locator("xpath=..");
  expect(await dragColumn(page, grip, 40)).toBeGreaterThan(20);
  expect(await dragColumn(page, grip, -40)).toBeLessThan(-20);

  // The buttons stand in their own column, to the right of the column "Files changed".
  const headRight = ((await head.boundingBox())?.x ?? 0) + ((await head.boundingBox())?.width ?? 0);
  for (const button of await region.getByRole("button", { name: "Compare with current" }).all()) {
    expect(((await button.boundingBox())?.x ?? 0) + 1).toBeGreaterThanOrEqual(headRight);
  }

  // The button of the current snapshot is grey and says why.
  const grey = region.getByRole("button", { name: "Compare with current", disabled: true });
  await expect(grey).toHaveAttribute("title", /current snapshot/);

  // A snapshot names how many files it holds.
  await expect(region.locator("tbody tr").first().locator("td").nth(3)).not.toHaveText("—");
});

test("Back from another screen finds the filter, the sort, the row and the scroll of Change (ADR 0157)", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const grid = await openManyChange(page, harness, "changeback");

  const search = page.getByRole("searchbox", { name: "Search by qualified name" });
  await search.fill("Item0");
  await grid.getByRole("button", { name: "Symbol" }).click();
  await expect(grid.getByRole("columnheader", { name: /Symbol/ })).toHaveAttribute(
    "aria-sort",
    "ascending",
  );
  // A press on a cell that is no link selects the row; then the list is scrolled.
  await grid.locator("tbody tr").nth(3).locator("td").last().click();
  const selected = await grid.locator("tr[aria-selected='true']").getAttribute("id");
  expect(selected).not.toBeNull();
  const list = scroller(page, "grid", "Symbols the change touches");
  await list.evaluate((el) => el.scrollTo(0, 300));
  const scrolled = await list.evaluate((el) => el.scrollTop);
  expect(scrolled).toBeGreaterThan(0);
  // The filter and the sort are in the address; the scroll is written a moment after the last move.
  await expect.poll(() => page.url()).toContain("q=Item0");
  await expect
    .poll(() =>
      page.evaluate(
        () =>
          (history.state as { views?: { change?: { data?: { scrolls?: { symbols?: number } } } } })
            ?.views?.change?.data?.scrolls?.symbols ?? 0,
      ),
    )
    .toBe(scrolled);

  // Another screen has an address without the query of Change.
  await page.getByRole("link", { name: "Projects", exact: true }).click();
  expect(page.url()).not.toContain("q=Item0");
  await page.goBack();

  await expect(page.getByRole("searchbox", { name: "Search by qualified name" })).toHaveValue(
    "Item0",
  );
  const back = page.getByRole("grid", { name: "Symbols the change touches" });
  await expect(back.getByRole("columnheader", { name: /Symbol/ })).toHaveAttribute(
    "aria-sort",
    "ascending",
  );
  await expect.poll(() => list.evaluate((el) => el.scrollTop)).toBe(scrolled);
  await expect(back.locator("tr[aria-selected='true']")).toHaveAttribute("id", selected ?? "");
});
