// The pictures of the code: the bundled edges, the code map, the matrix of the modules, the layers as bands, the sequence diagram of a
// method and the hotspots of the statistics (ADR 0192, 0196, 0197, 0194).
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/matrix, layers-picture, sequence and hotspots.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Page } from "@playwright/test";
import {
  addLayeredProject,
  addShopProject,
  expect,
  inEachTheme,
  keepLaunchFile,
  listedProject,
  openInExplorer,
  SCAN_MS,
  selectMember,
  shot,
  showTab,
  startScan,
  submitFolder,
  addScannedProject,
  type Harness,
} from "./fixtures";

const SCAN_SETTLE_MS = 1500;
const ROOT = path.resolve(import.meta.dirname, "../..");
const MATRIX = path.join(ROOT, "docs/screenshots/matrix");
const BANDS = path.join(ROOT, "docs/screenshots/layers-picture");
const SEQUENCE = path.join(ROOT, "docs/screenshots/sequence");
const HOTSPOTS = path.join(ROOT, "docs/screenshots/hotspots");
const BUNDLED = path.join(ROOT, "docs/screenshots/bundled");
const CODE_MAP = path.join(ROOT, "docs/screenshots/code-map");
const CALL_PATH = path.join(ROOT, "docs/screenshots/call-path");

const SOURCE = [
  "namespace Shop;",
  "",
  "public class Pricing",
  "{",
  "    public int Price(int item) { return item * 2; }",
  "    public bool Valid(int item) { return item > 0; }",
  "}",
  "",
  "public class Basket",
  "{",
  "    private readonly Pricing pricing = new Pricing();",
  "",
  "    public int Total(int[] items)",
  "    {",
  "        var sum = 0;",
  "        foreach (var item in items)",
  "        {",
  "            if (pricing.Valid(item)) { sum += pricing.Price(item); }",
  "        }",
  "        return sum;",
  "    }",
  "}",
  "",
].join("\n");

/** Opens the dependencies of a layered project on the level "Modules" in the given view. */
async function openModuleView(
  page: Page,
  harness: Harness,
  name: string,
  view: string,
  add = addLayeredProject,
): Promise<void> {
  const row = await add(page, harness, name);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByRole("link", { name: "Dependencies" }).click();
  await page.getByRole("button", { name: "Modules", exact: true }).click();
  await page.getByLabel("View", { exact: true }).selectOption({ label: view });
}

inEachTheme("shows the modules as a matrix", async (page, harness, info, theme) => {
  await openModuleView(page, harness, `matrix${theme}`, "Matrix");
  await expect(page.getByRole("table").first()).toBeVisible({ timeout: SCAN_MS });
  await page
    .getByRole("button", { name: / uses .*: \d+/ })
    .first()
    .click();
  await shot(page, MATRIX, `matrix-${theme}`, info);
});

inEachTheme("shows the modules as bundled edges", async (page, harness, info, theme) => {
  await openModuleView(page, harness, `bundled${theme}`, "Bundled", addShopProject);
  await expect(page.getByRole("img", { name: /Bundled dependencies/ })).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, BUNDLED, `bundled-${theme}`, info);
});

inEachTheme("draws the layers as bands", async (page, harness, info, theme) => {
  const row = await addLayeredProject(page, harness, `bands${theme}`);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByRole("link", { name: "Dependencies" }).click();
  await page.getByLabel("View", { exact: true }).selectOption({ label: "Picture" });
  await expect(page.getByRole("group").filter({ hasText: "Domain" }).first()).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, BANDS, `layers-picture-${theme}`, info);
});

inEachTheme("draws the calls of a method as a sequence", async (page, harness, info, theme) => {
  const row = await addScannedProject(page, harness, `sequence${theme}`, SOURCE);
  await selectMember(page, row, { namespace: "Shop", type: "Basket", member: /Total/ });
  await page.setViewportSize({ width: 1680, height: 900 });
  await page.getByRole("tab", { name: "Sequence" }).click();
  const arrow = page.getByRole("button", { name: /^Call 1:/ });
  await expect(arrow).toBeVisible({ timeout: SCAN_MS });
  await arrow.click();
  await shot(page, SEQUENCE, `sequence-${theme}`, info);
});

inEachTheme("shows the call path between two symbols", async (page, harness, info, theme) => {
  const row = await addScannedProject(page, harness, `callpath${theme}`, SOURCE);
  await selectMember(page, row, { namespace: "Shop", type: "Basket", member: /Total/ });
  await page.getByRole("button", { name: "Path", exact: true }).click();
  await page.getByRole("menuitem", { name: "From object" }).click();
  await expect(page.getByText("Symbols this one can reach")).toBeVisible({ timeout: SCAN_MS });
  await page.getByRole("button", { name: /Price/ }).first().click();
  await page.getByRole("button", { name: "Take as target" }).click();
  await expect(page.getByText(/1 path, searched/)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, CALL_PATH, `call-path-${theme}`, info);
});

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

inEachTheme("shows the code map of the statistics", async (page, harness, info, theme) => {
  const row = await addShopProject(page, harness, `codemap${theme}`);
  await row.click({ position: { x: 4, y: 4 } });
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
  await page.getByRole("button", { name: /Order\.cs: \d+ lines, complexity \d+$/ }).click();
  await shot(page, CODE_MAP, `code-map-${theme}`, info);
});
