// The timeline of the screen "Change" with several target snapshots (ADR 0278, mock 145 c): every
// dot sits on the line, in a narrow and in a wide window. And the failure of a comparison belongs to
// the pair that was read: it does not outlive a new read. The data are invented.
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Page } from "@playwright/test";
import {
  expect,
  addScannedProject,
  SCAN_MS,
  shot,
  showTab,
  startScan,
  test,
  type Harness,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/change");
/** Where the line sits below the top of a point: its top edge (7 px) and half its height (1.5 px). */
const LINE_CENTRE = 8.5;
const SOURCES = [1, 2, 3, 4].map((round) =>
  [
    "namespace Shop.Pricing {",
    `public class Price { public decimal Round(decimal value) { return ${round}; } }`,
    `public class Extra${round} { public decimal Apply() { return ${round}; } } }`,
    "",
  ].join("\n"),
);

/** Adds a folder project and scans it once for every source, so that it holds four snapshots. */
async function addManySnapshots(page: Page, harness: Harness, name: string): Promise<void> {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  const file = path.join(folder, `${name}.cs`);
  const row = await addScannedProject(page, harness, name, SOURCES[0] ?? "", {}, folder);
  await row.click({ position: { x: 4, y: 4 } });
  for (const [index, source] of SOURCES.slice(1).entries()) {
    writeFileSync(file, source);
    await showTab(page, "Scan");
    await startScan(page);
    await expect(page.getByRole("button", { name: "Compare with current" })).toHaveCount(
      index + 2,
      { timeout: SCAN_MS },
    );
  }
}

/** Ticks every stored snapshot and compares them. */
async function compareAll(page: Page): Promise<void> {
  const list = page.getByRole("region", { name: "Stored snapshots" });
  for (const box of await list.locator("tbody").getByRole("checkbox").all()) {
    await box.check();
  }
  await list.getByRole("button", { name: "Compare selected" }).click();
}

/** The name of the list of the timeline (`change-view-timeline-label`). */
const TIMELINE = "Chosen snapshots in order of time";

/**
 * The vertical centre of the dots and of the line of the timeline, read in one step inside the
 * page. Two reads from the test side (every point on its own, then the first point again for the
 * line) could fall on two layouts when the page moved in between, and then compared a dot of one
 * layout with the line of the other (issue #2424, 130 and 145 px apart). Only the list of the
 * timeline counts, not any other list of the page.
 */
async function centres(page: Page): Promise<{ dots: number[]; line: number }> {
  const timeline = page.getByRole("list", { name: TIMELINE });
  await expect(timeline).toBeVisible();
  return timeline.evaluate((list, lineCentre) => {
    const points = [...list.querySelectorAll(":scope > li")];
    const dots = points.map((point) => {
      const dot = point.querySelector(":scope > span, :scope > button > span");
      const box = dot?.getBoundingClientRect();
      return (box?.y ?? 0) + (box?.height ?? 0) / 2;
    });
    return { dots, line: (points[0]?.getBoundingClientRect().y ?? 0) + lineCentre };
  }, LINE_CENTRE);
}

for (const width of [700, 1440]) {
  test(`every dot of the timeline sits on the line in a window ${width} px wide`, async ({
    page,
    harness,
  }, info) => {
    await page.setViewportSize({ width, height: 900 });
    await addManySnapshots(page, harness, `timeline${width}`);
    await compareAll(page);
    await expect(page.getByRole("button", { name: "Change selection" })).toBeVisible();
    const { dots, line } = await centres(page);
    expect(dots.length).toBeGreaterThanOrEqual(3);
    for (const dot of dots) {
      expect(Math.abs(dot - line)).toBeLessThan(2);
    }
    await shot(page, SHOTS, `timeline-${width}`, info, { x: 0, y: 0, width, height: 260 });
  });
}

test("a failure of a comparison goes with the pair: a new pair and a new page read are free of it", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await addManySnapshots(page, harness, "timelinefail");
  let failing = true;
  await page.route("**/api/v1/commands/scans.impact", (route) =>
    failing ? route.fulfill({ status: 409, json: { code: "CMP-301" } }) : route.continue(),
  );
  await page.getByRole("link", { name: "Change", exact: true }).click();
  // The pair the registry chose cannot be compared: a calm hint, no error, the target is chosen.
  await expect(page.getByText(/has no matching base yet/)).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(page.getByLabel("Target (after)")).not.toHaveValue("");
  // A pair that the user picks fails with the code, and goes with the next read.
  await page.getByLabel("Base (before)").selectOption({ index: 1 });
  await page.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("CMP-301");
  failing = false;
  await page.reload();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(page.getByText(/has no matching base yet/)).toHaveCount(0);
});
