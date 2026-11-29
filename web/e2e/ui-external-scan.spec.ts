// A scan that another program runs (the console, its watch mode, an agent) is shown on the project
// page: its state, a table of the scans of other programs, and the scan buttons greyed out with
// the reason (ADR 0120). The server is the real one; the project list and the job list are
// answered by the test with what the job register would hold. `UPDATE_SCREENSHOTS=1` writes the
// screens to docs/screenshots/external-scan/.
import path from "node:path";
import type { Page, WebSocketRoute } from "@playwright/test";
import { expect, selectScannedProject, shot, showTab, test, watchEventStream } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/external-scan");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE =
  "namespace Prog;\n\npublic class Counter\n{\n    public int Next(int a) { return a + 1; }\n}\n";
const STARTED_MS = 1_800_000_000_000;

interface Register {
  /** Whether a console scan runs now. */
  external: boolean;
  /** The project of the last list that was answered. */
  project: number;
  stream: WebSocketRoute | null;
}

/** Answers the project list and the job list as if a console scan of every project ran. */
async function fakeRegister(page: Page, name: string): Promise<Register> {
  const register: Register = { external: false, project: 0, stream: null };
  await watchEventStream(page, (socket) => (register.stream = socket));
  await page.route("**/api/v1/commands/projects.list", async (route) => {
    const response = await route.fetch();
    const rows = (await response.json()) as { id: number; name: string }[];
    register.project = rows.find((row) => row.name === name)?.id ?? register.project;
    await route.fulfill({
      response,
      json: rows.map((row) =>
        register.external && row.id === register.project
          ? { ...row, running: true, running_in: "terminal" }
          : row,
      ),
    });
  });
  await page.route("**/api/v1/commands/jobs.list", async (route) => {
    const { project } = register;
    const jobs = register.external
      ? [
          {
            id: "r2",
            kind: "scan",
            project,
            origin: "terminal",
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
          },
        ]
      : [];
    await route.fulfill({ json: { schema: 2, jobs } });
  });
  return register;
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: "ignoreErrors" });
});

for (const theme of THEMES) {
  test.describe(`a scan of the console (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`greys out a new scan, offers to stop this one and lists it, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
      const register = await fakeRegister(page, `ext${theme}`);
      await selectScannedProject(page, harness, `ext${theme}`, SOURCE);
      register.external = true;
      await expect.poll(() => register.stream !== null && register.project > 0).toBe(true);
      register.stream?.send(
        JSON.stringify({
          type: "job_changed",
          job: 2,
          kind: "scan",
          project: register.project,
          origin: "terminal",
          status: "running",
        }),
      );
      await showTab(page, "Scan");
      const scanAgain = page.getByRole("button", { name: "Scan again" }).first();
      // The watcher of the server tells the progress like that of a scan of the app; the report is
      // repeated, as the server does, until the page shows it.
      await expect(async () => {
        register.stream?.send(
          JSON.stringify({
            type: "scan_progressed",
            project: register.project,
            stage: "analyze",
            done: 2364,
            total: 3812,
            elapsed_ms: 8300,
          }),
        );
        await expect(page.getByRole("button", { name: /Cancel/ })).toBeEnabled({ timeout: 1000 });
      }).toPass();
      await expect(scanAgain).toBeDisabled();
      await expect(scanAgain).toHaveAttribute("title", /in the console/);
      // A scan of the console can be stopped from here (ADR 0120); only an agent's cannot.
      await expect(page.getByRole("button", { name: /Cancel/ })).toBeEnabled();
      const list = page.getByRole("region", { name: "Scans of other programs" });
      await expect(list.getByText("in the console")).toBeVisible();
      await expect(list.getByText(/2,364 of 3,812/)).toBeVisible();
      await shot(page, SHOTS, `external-scan-${theme}`, info);
      await list.scrollIntoViewIfNeeded();
      await shot(page, SHOTS, `external-scan-list-${theme}`, info);
    });
  });
}
