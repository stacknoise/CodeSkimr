// The project of the pictures in the manual: a fixed part of CodeSkimr's own source, so that every
// view of the manual is well filled (layers, many types, calls and uses). The pictures stay
// reproducible: the folder is a copy of this repository's checkout (a refresh renews them for the
// commit it is made on), only invented paths show (`/tmp/demo/projects/codeskimr`).
import { cpSync, mkdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import {
  expect,
  keepLaunchFile,
  openInExplorer,
  SCAN_MS,
  SCANNED_STATE,
  submitFolder,
  test,
  type Harness,
} from "./fixtures";

/** The name of the project in the list. */
export const SHOWCASE = "codeskimr";
/** The folder of the repository that the project holds: all crates, so that every layer of its own
 * architecture that the file `.codeskimr.toml` names has code (about 290 000 lines of Rust). */
const CRATES = "crates";
/** Folders that are not copied: build output and the generated grammar of ABAP, which is not
 * CodeSkimr's own code and which `.codeskimr.toml` leaves out of a scan as well. */
const LEFT_OUT = ["target", "vendor"];
const REPO = path.resolve(import.meta.dirname, "../..");
/** An invented place, so that no path of a machine shows in a picture. */
const DEMO_FOLDER = path.join(tmpdir(), "demo", "projects", SHOWCASE);
/** How long the scan of the whole source may take on a slow machine, and the limit of a test that
 * has to wait for it (the scan is part of the first test that needs the project). */
const SHOWCASE_SCAN_MS = 240_000;
const SHOWCASE_TEST_MS = 360_000;
/** How long the list may take to show the project that an earlier test of the file added. */
const LISTED_MS = 4000;

/** Copies the fixed part of the source to the invented folder (once per worker). */
let copied = false;
function prepareFolder(): string {
  if (!copied) {
    rmSync(DEMO_FOLDER, { recursive: true, force: true });
    mkdirSync(DEMO_FOLDER, { recursive: true });
    cpSync(path.join(REPO, ".codeskimr.toml"), path.join(DEMO_FOLDER, ".codeskimr.toml"));
    cpSync(path.join(REPO, CRATES), path.join(DEMO_FOLDER, CRATES), {
      recursive: true,
      filter: (source) => !LEFT_OUT.some((name) => source.split(path.sep).includes(name)),
    });
    copied = true;
  }
  return DEMO_FOLDER;
}

/** Opens the UI and returns the button of the showcase project: it is added and scanned when the
 * server has not got it yet (the first test of a file starts without projects), otherwise it is
 * taken from the list. */
export async function openShowcaseList(page: Page, harness: Harness): Promise<Locator> {
  test.setTimeout(SHOWCASE_TEST_MS);
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  const open = page.getByRole("button", { name: `Open ${SHOWCASE}` });
  try {
    await open.waitFor({ timeout: LISTED_MS });
  } catch {
    await submitFolder(page, prepareFolder());
  }
  await expect(open).toBeVisible({ timeout: SHOWCASE_SCAN_MS });
  await expect(open.getByRole("img", { name: SCANNED_STATE })).toBeVisible({
    timeout: SHOWCASE_SCAN_MS,
  });
  return open;
}

/** Opens the showcase project in the explorer. */
export async function openShowcase(page: Page, harness: Harness): Promise<void> {
  const row = await openShowcaseList(page, harness);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await expect(page.getByRole("tree")).toBeVisible({ timeout: SCAN_MS });
}

/** Finds a symbol with the quick search and opens it in the explorer (the first hit is taken: the
 * name is chosen so that the symbol itself comes first). */
export async function openSymbol(page: Page, query: string, heading: string): Promise<void> {
  await expect(page.getByText("Reading the structure")).toBeHidden({ timeout: SCAN_MS });
  await page.keyboard.press("Control+k");
  await page.getByRole("combobox").fill(query);
  await expect(page.getByRole("option").first()).toBeVisible({ timeout: SCAN_MS });
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { name: heading, exact: true })).toBeVisible();
}

/** Starts a file of screens without the projects that earlier tests left (only when screens are
 * written: a normal run keeps them, some specs rely on them, #1207), so that the lists and the
 * status bar of the pictures name the showcase project alone. The scan of it starts again. */
export async function startWithoutProjects(harness: Harness): Promise<void> {
  if (process.env["UPDATE_SCREENSHOTS"] === "1") {
    await harness.wipeProjects();
  }
}
