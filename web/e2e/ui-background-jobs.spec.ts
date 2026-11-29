// The panel of the background processes (ADR 0123): the button in the top bar with its number,
// the drawer with the open jobs and the ended ones, the stop button greyed out for an agent. The
// server is the real one; the job list is answered by the test. `UPDATE_SCREENSHOTS=1` writes the
// screens to docs/screenshots/background-jobs/.
import path from "node:path";
import type { Page } from "@playwright/test";
import { expect, selectScannedProject, shot, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/background-jobs");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE =
  "namespace Prog;\n\npublic class Counter\n{\n    public int Next(int a) { return a + 1; }\n}\n";
const STARTED_MS = Date.now() - 120_000;

function job(fields: Record<string, unknown>): Record<string, unknown> {
  return {
    kind: "scan",
    project: 1,
    origin: "browser",
    mode: "full",
    status: "running",
    stage: "analyze",
    language: null,
    done: 2364,
    total: 3812,
    stage_elapsed_ms: 8300,
    started_ms: STARTED_MS,
    updated_ms: STARTED_MS + 9000,
    ended_ms: null,
    code: null,
    snapshot: null,
    cancelable: true,
    ...fields,
  };
}

const JOBS = [
  job({ id: "s5", kind: "level2", language: "rust", stage: "level2", done: 12, total: 40 }),
  job({ id: "r2", origin: "mcp", cancelable: false, done: 100, total: 0 }),
  job({
    id: "s4",
    kind: "export",
    mode: null,
    status: "failed",
    code: "JOB-102",
    ended_ms: STARTED_MS + 60_000,
    cancelable: false,
  }),
  job({
    id: "s3",
    kind: "stats",
    mode: null,
    status: "finished",
    ended_ms: STARTED_MS + 30_000,
    cancelable: false,
  }),
];

async function fakeList(page: Page): Promise<void> {
  await page.route("**/api/v1/commands/jobs.list", (route) =>
    route.fulfill({ json: { schema: 2, jobs: JOBS } }),
  );
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: "ignoreErrors" });
});

for (const theme of THEMES) {
  test.describe(`the panel of the background processes (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`lists what runs and what ended, ${theme}`, async ({ page, harness }, info) => {
      await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
      await fakeList(page);
      await selectScannedProject(page, harness, `bg${theme}`, SOURCE);
      const button = page.getByRole("button", { name: /Background processes, 2 running/ });
      await expect(button).toBeVisible();
      await button.click();
      const panel = page.getByRole("dialog", { name: "Background processes" });
      await expect(panel).toBeVisible();
      await expect(panel.getByText("Level 2 check (rust)")).toBeVisible();
      const cancel = panel.getByRole("button", { name: "Cancel" });
      await expect(cancel.first()).toBeEnabled();
      await expect(cancel.nth(1)).toBeDisabled();
      await shot(page, SHOTS, `running-${theme}`, info);
      await panel.getByRole("tab", { name: /^Ended/ }).click();
      await expect(panel.getByText("Export as HTML")).toBeVisible();
      await expect(panel.getByRole("button", { name: "Clear list" })).toBeEnabled();
      await shot(page, SHOTS, `ended-${theme}`, info);
      await page.keyboard.press("Escape");
      await expect(panel).toBeHidden();
      await expect(
        page.getByRole("button", { name: /one process failed|2 running/ }),
      ).toBeFocused();
    });
  });
}
