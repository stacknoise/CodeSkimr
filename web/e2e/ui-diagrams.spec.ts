// The pictures of the code: the bundled edges, the code map, the matrix of the modules, the layers as bands, the sequence diagram of a
// method and the hotspots of the statistics (ADR 0192, 0196, 0197, 0194). All but the hotspots are
// taken on the showcase project (showcase.ts), so that the diagrams are well filled.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/matrix, layers-picture, sequence and hotspots.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Page } from "@playwright/test";
import {
  expect,
  inEachTheme,
  keepLaunchFile,
  listedProject,
  SCAN_MS,
  shot,
  showTab,
  startScan,
  submitFolder,
  type Harness,
  test,
} from "./fixtures";
import { openShowcase, openSymbol, startWithoutProjects } from "./showcase";

const SCAN_SETTLE_MS = 1500;
/** Where the picture of the layers is zoomed into, how far, and how long it settles. */
const BANDS_FOCUS = { x: 580, y: 140 };
const BANDS_ZOOM_STEPS = 3;
const BANDS_ZOOM_WHEEL = 300;
const BANDS_SETTLE_MS = 500;
const ROOT = path.resolve(import.meta.dirname, "../..");
const MATRIX = path.join(ROOT, "docs/screenshots/matrix");
const BANDS = path.join(ROOT, "docs/screenshots/layers-picture");
const SEQUENCE = path.join(ROOT, "docs/screenshots/sequence");
const HOTSPOTS = path.join(ROOT, "docs/screenshots/hotspots");
const BUNDLED = path.join(ROOT, "docs/screenshots/bundled");
const CODE_MAP = path.join(ROOT, "docs/screenshots/code-map");
const CALL_PATH = path.join(ROOT, "docs/screenshots/call-path");
/** A function of the showcase project that calls several others in other layers. */
const SEQUENCE_FUNCTION = "impact_of_change";
/** The start of the call path: a function of the layer "domain", which uses nothing outside of it. */
const PATH_START = "compare_symbols";

/** Opens the dependencies of the showcase project on the level "Modules" in the given view. */
async function openModuleView(page: Page, harness: Harness, view: string): Promise<void> {
  await openShowcase(page, harness);
  await page.getByRole("link", { name: "Dependencies" }).click();
  await page.getByRole("button", { name: "Modules", exact: true }).click();
  await page.getByLabel("View", { exact: true }).selectOption({ label: view });
}

test("starts the screens without the projects of earlier tests", async ({ harness }) => {
  await startWithoutProjects(harness);
});

inEachTheme("shows the modules as a matrix", async (page, harness, info, theme) => {
  await openModuleView(page, harness, "Matrix");
  await expect(page.getByRole("table").first()).toBeVisible({ timeout: SCAN_MS });
  await page
    .getByRole("button", { name: / uses .*: \d+/ })
    .first()
    .click();
  await page.getByLabel("Zoom").selectOption({ label: "50 %" });
  await shot(page, MATRIX, `matrix-${theme}`, info);
});

inEachTheme("shows the modules as bundled edges", async (page, harness, info, theme) => {
  await openModuleView(page, harness, "Bundled");
  await expect(page.getByRole("img", { name: /Bundled dependencies/ })).toBeVisible({
    timeout: SCAN_MS,
  });
  await expect(page.getByText(/^[1-9]\d* modules/)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, BUNDLED, `bundled-${theme}`, info);
});

inEachTheme("draws the layers as bands", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await page.getByRole("link", { name: "Dependencies" }).click();
  await page.getByLabel("View", { exact: true }).selectOption({ label: "Picture" });
  await expect(page.getByRole("group").filter({ hasText: "domain" }).first()).toBeVisible({
    timeout: SCAN_MS,
  });
  // The whole picture of 2 700 types is tall: zoom into its top, so that the boxes can be read.
  await page.mouse.move(BANDS_FOCUS.x, BANDS_FOCUS.y);
  for (let step = 0; step < BANDS_ZOOM_STEPS; step += 1) {
    await page.mouse.wheel(0, -BANDS_ZOOM_WHEEL);
  }
  await page.waitForTimeout(BANDS_SETTLE_MS);
  await shot(page, BANDS, `layers-picture-${theme}`, info);
});

inEachTheme("draws the calls of a method as a sequence", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await openSymbol(page, SEQUENCE_FUNCTION, SEQUENCE_FUNCTION);
  await page.setViewportSize({ width: 1680, height: 900 });
  await page.getByRole("tab", { name: "Sequence" }).click();
  const arrow = page.getByRole("button", { name: /^Call 1:/ });
  await expect(arrow).toBeVisible({ timeout: SCAN_MS });
  await arrow.click();
  await shot(page, SEQUENCE, `sequence-${theme}`, info);
});

inEachTheme("shows the call path between two symbols", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await openSymbol(page, PATH_START, PATH_START);
  await page.getByRole("button", { name: "Path", exact: true }).click();
  await page.getByRole("menuitem", { name: "From object" }).click();
  await expect(page.getByText("Symbols this one can reach")).toBeVisible({ timeout: SCAN_MS });
  // A target in the same layer that is reached over more than one step: the picture shows a real
  // path with several boxes.
  await page
    .getByRole("button", { name: / [2-9] steps? / })
    .filter({ hasText: "codeskimr_domain" })
    .first()
    .click();
  await page.getByRole("button", { name: "Take as target" }).click();
  await expect(page.getByText(/\d+ paths?, searched/)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, CALL_PATH, `call-path-${theme}`, info);
});

inEachTheme("shows the code map of the statistics", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await page.getByRole("link", { name: "Statistics" }).click();
  await page.getByRole("tab", { name: "Code map" }).click();
  await expect(page.getByRole("group", { name: /Code map of the files/ })).toBeVisible({
    timeout: SCAN_MS,
  });
  // The overview shows the folders; the picture of the manual looks into the first one.
  await page
    .getByRole("button", { name: / lines in \d+ files?, complexity / })
    .first()
    .click();
  await expect(page.getByRole("button", { name: / lines, complexity \d+$/ }).first()).toBeVisible();
  // A file is chosen, so that the panel on the right names a file of the folder that is shown.
  await page
    .getByRole("button", { name: /\.rs: \d+ lines, complexity \d+$/ })
    .first()
    .click();
  await shot(page, CODE_MAP, `code-map-${theme}`, info);
});

// Last, because it adds projects of its own that the pictures before it would show in their lists.
/** One C# file whose body changes with `round`, so that each scan records a change. */
function round(n: number): string {
  const body = Array.from({ length: n + 1 }, (_, i) => `        if (a > ${i}) { a += ${i}; }`);
  return `namespace Shop;\n\npublic class Calc\n{\n    public int Run(int a)\n    {\n${body.join("\n")}\n        return a;\n    }\n}\n`;
}

inEachTheme("shows the hotspots of the statistics", async (page, harness, info, theme) => {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), `hot${theme}`);
  mkdirSync(folder);
  writeFileSync(path.join(folder, "Calc.cs"), round(0));
  writeFileSync(
    path.join(folder, "Other.cs"),
    "namespace Shop;\n\npublic class Other\n{\n    public int One() { return 1; }\n}\n",
  );
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  const open = await listedProject(page, `hot${theme}`);
  await open.click({ position: { x: 4, y: 4 } });
  for (let n = 1; n <= 6; n += 1) {
    writeFileSync(path.join(folder, "Calc.cs"), round(n * 3));
    await showTab(page, "Scan");
    await startScan(page);
    // The list of snapshots keeps at most five, so its length cannot tell that a scan ended.
    await page.waitForTimeout(SCAN_SETTLE_MS);
    await expect(
      page.getByRole("button", { name: "Background processes, none running" }),
    ).toBeVisible({ timeout: SCAN_MS });
  }
  await page.getByRole("link", { name: "Statistics" }).click();
  await page.getByRole("tab", { name: "Hotspots" }).click();
  await expect(page.getByRole("group", { name: "Files by changes and complexity" })).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, HOTSPOTS, `hotspots-${theme}`, info);
});
