import { spawn, type ChildProcessWithoutNullStreams } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { createInterface } from "node:readline";
import {
  test as base,
  expect,
  type Locator,
  type Page,
  type TestInfo,
  type WebSocketRoute,
} from "@playwright/test";

/** The server of the tests: the real one, over an in-memory keystore (crates/app/src/e2e.rs). */
export interface Harness {
  /** Address of the server, such as `http://127.0.0.1:41234`. */
  url: string;
  /** Asks the server for a new launch code and returns the file that carries it. */
  launchFile(): Promise<string>;
  /** Forgets the theme and language the server stored, so that a test starts as a new installation. */
  resetPreferences(): Promise<void>;
  /** Removes every project the server holds, so that a screen starts with an empty data folder. */
  wipeProjects(): Promise<void>;
  /** The address of the Git folder that plays the remote (only a server started for work in progress). */
  remoteUrl: string | null;
  /** Runs a command on that remote (`remote_branch <name>`, `remote_commit <name>`) and waits for it. */
  remote(command: string): Promise<void>;
}

const REPO = path.resolve(import.meta.dirname, "../..");
const STARTUP_MS = 600_000;

/** Starts the test server of the Rust side: the shell that prints the markers of the harness. */
function spawnServer(withWork: boolean): ChildProcessWithoutNullStreams {
  return spawn(
    "cargo",
    ["test", "-p", "codeskimr", "e2e_server", "--", "--ignored", "--nocapture", "--test-threads=1"],
    {
      cwd: REPO,
      env: {
        ...process.env,
        CODESKIMR_E2E_UI_DIR: path.resolve(REPO, "web/dist"),
        ...(withWork ? { CODESKIMR_E2E_WORK: "1" } : {}),
      },
    },
  );
}

/** The calls of the harness: each writes a command to the server and waits for its answer. */
function harnessOf(
  child: ChildProcessWithoutNullStreams,
  url: string,
  waiting: ((file: string) => void)[],
  queues: { resets: (() => void)[]; wipes: (() => void)[]; remotes: (() => void)[] },
  remoteUrl: string | null,
): Harness {
  return {
    url,
    launchFile: () =>
      new Promise((done) => {
        waiting.push(done);
        child.stdin.write("launch\n");
      }),
    resetPreferences: () =>
      new Promise((done) => {
        queues.resets.push(done);
        child.stdin.write("reset\n");
      }),
    wipeProjects: () =>
      new Promise((done) => {
        queues.wipes.push(done);
        child.stdin.write("wipe\n");
      }),
    remoteUrl,
    remote: (command) =>
      new Promise((done) => {
        queues.remotes.push(done);
        child.stdin.write(`${command}\n`);
      }),
  };
}

function start(
  withWork: boolean,
): Promise<{ child: ChildProcessWithoutNullStreams; harness: Harness }> {
  const child = spawnServer(withWork);
  const waiting: ((file: string) => void)[] = [];
  const queues = {
    resets: [] as (() => void)[],
    wipes: [] as (() => void)[],
    remotes: [] as (() => void)[],
  };
  let remoteUrl: string | null = null;
  return new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("exit", (code) => reject(new Error(`the test server stopped (${code})`)));
    // The test runner puts its own text in front of the first line, so the markers are searched.
    createInterface({ input: child.stdout }).on("line", (line) => {
      const url = /E2E_URL=(\S+)/.exec(line)?.[1];
      const file = /E2E_LAUNCH_FILE=(.+)$/.exec(line)?.[1];
      const remote = /E2E_REMOTE_URL=(\S+)/.exec(line)?.[1];
      if (remote !== undefined) {
        remoteUrl = remote;
      } else if (line.includes("E2E_REMOTE=done")) {
        queues.remotes.shift()?.();
      } else if (line.includes("E2E_RESET=done")) {
        queues.resets.shift()?.();
      } else if (line.includes("E2E_WIPE=done")) {
        queues.wipes.shift()?.();
      } else if (url !== undefined) {
        resolve({ child, harness: harnessOf(child, url, waiting, queues, remoteUrl) });
      } else if (file !== undefined) {
        waiting.shift()?.(file);
      }
    });
  });
}

/** The spec file whose test ran last on this worker: when the screens of the manual are written
 * (`UPDATE_SCREENSHOTS=1`), a new file starts without the projects of the one before, so that the
 * status bar of its screens does not count what other screens left. A normal run keeps them: some
 * specs rely on them (#1207). */
let lastSpecFile = "";

/** Whether the first test of `file` starts without projects: only a spec that writes screens does. */
function startsClean(file: string): boolean {
  return (
    process.env["UPDATE_SCREENSHOTS"] === "1" &&
    file !== lastSpecFile &&
    readFileSync(file, "utf8").includes(SCREENS_FOLDER)
  );
}

/** The folder of the manual's screens, which the specs that write them name. */
const SCREENS_FOLDER = "docs/screenshots";

/** The fixtures of a server: with `withWork` it runs the timer of the work in progress over a remote
 * that exists only in the test build (ADR 0315). */
function extendedBy(withWork: boolean) {
  return base.extend<{ freshInstallation: void }, { harness: Harness }>({
    // Every test starts without stored preferences, as the first start of a new installation; when
    // screens are written, the first test of a spec file starts without projects (the tests of one
    // file may build on each other).
    freshInstallation: [
      async ({ harness }, use, testInfo) => {
        await harness.resetPreferences();
        // A test of the work in progress adds its project and follows its branches itself, so it
        // never finds the project or the switch of the test before it on the server of the worker.
        if (withWork || startsClean(testInfo.file)) {
          await harness.wipeProjects();
        }
        lastSpecFile = testInfo.file;
        await use();
      },
      { auto: true },
    ],
    harness: [
      // eslint-disable-next-line no-empty-pattern
      async ({}, use) => {
        const { child, harness } = await start(withWork);
        await use(harness);
        child.removeAllListeners("exit");
        child.stdin.end();
      },
      { scope: "worker", timeout: STARTUP_MS },
    ],
  });
}

export const test = extendedBy(false);

/** Like `test`, with the timer of the work in progress and a remote of the test build. */
export const workTest = extendedBy(true);

export { expect };

/** The text of a launch file, and a copy of it that stays when the server deletes the original. */
export function keepLaunchFile(file: string): { copy: string; text: string } {
  const copy = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), "launch-copy.html");
  copyFileSync(file, copy);
  return { copy, text: readFileSync(copy, "utf8") };
}

/** Records every violation of the content security policy of the page. */
export async function watchPolicy(page: Page): Promise<() => Promise<string[]>> {
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as unknown as { __violations: string[] }).__violations = seen;
    document.addEventListener("securitypolicyviolation", (event) => {
      seen.push(`${event.violatedDirective} ${event.blockedURI}`);
    });
  });
  return () => page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
}

/** The states a project has once its scan is over: current, or a tool is missing (the machine of
 * a test has no indexer), or stage 2 failed. */
export const SCANNED_STATE = /^(current|\d+ tools? missing|Exact check failed)$/;

/** A scan in a debug build loads the language packs and takes a few seconds. */
export const SCAN_MS = 60_000;

/** The button that opens the project `name` in the list: the whole label, whatever the case, so
 * that "Open Shop" is not also the button of a project that only starts with "shop". */
export function openProjectButton(page: Page, name: string): Locator {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return page.getByRole("button", { name: new RegExp(`^Open ${escaped}$`, "i") });
}

/** Adding a project shows the tab "Scan" of its page once the stream reports the scan; the list
 * names the project from then on. */
export async function leaveScanScreen(page: Page, name: string): Promise<void> {
  await expect(openProjectButton(page, name)).toBeVisible({
    timeout: SCAN_MS,
  });
}

/** How long the button "New" may be covered before the window is taken as open on its own. */
const NEW_CLICK_MS = 1500;

/** The label of the source field of the window "New project". */
export const SOURCE_LABEL = /^(Folder|Repository address)$/;

/** Opens the window "New project": it is open on its own while the list is empty (it appears when
 * the list has been read), and then its background covers the button "New". */
export async function openNewForm(page: Page): Promise<void> {
  const window = page.getByRole("dialog", { name: "New project" });
  try {
    await page.getByRole("button", { name: "New", exact: true }).click({ timeout: NEW_CLICK_MS });
  } catch (error) {
    await expect(window, String(error)).toBeVisible();
  }
}

/** Shows the explorer for the project whose page is shown. */
export async function openInExplorer(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Open in explorer" }).click();
}

/** Opens the explorer of a scanned project's row and selects a member of a type in a namespace. */
export async function selectMember(
  page: Page,
  row: Locator,
  place: { namespace: string; type: string; member: RegExp },
): Promise<void> {
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByText(place.namespace, { exact: true }).click();
  await page.getByText(place.type, { exact: true }).click();
  await page.getByRole("button", { name: place.member }).first().click();
}

/** Shows a tab of the project page. */
export async function showTab(page: Page, name: string | RegExp): Promise<void> {
  await page.getByRole("tab", { name }).click();
}

/** Fills the form "New project" with the folder and sends it. */
export async function submitFolder(page: Page, folder: string): Promise<void> {
  await openNewForm(page);
  await page.getByLabel(SOURCE_LABEL).fill(folder);
  await page.getByRole("button", { name: "Add and scan" }).click();
}

/** Waits until the list names the project `name` with its finished scan; returns its row. */
export async function listedProject(page: Page, name: string) {
  await leaveScanScreen(page, name);
  const open = openProjectButton(page, name);
  await expect(open.getByRole("img", { name: SCANNED_STATE })).toBeVisible({ timeout: SCAN_MS });
  return open;
}

/** Opens the exact check of a project that is added and selected; the tab is shown afterwards. */
export async function selectExactCheck(
  page: Page,
  harness: Harness,
  name: string,
  source: string,
): Promise<void> {
  await selectScannedProject(page, harness, name, source);
  await showTab(page, /Exact check/);
}

/** Opens the UI, adds a folder (`folder`, a new one by default) with one C# file as the project `name` and waits until its scan
 * is listed. Returns the row of the project. */
export async function addScannedProject(
  page: Page,
  harness: Harness,
  name: string,
  source: string,
  extraFiles: Record<string, string> = {},
  folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name),
) {
  mkdirSync(folder);
  writeFileSync(path.join(folder, `${name}.cs`), source);
  for (const [file, text] of Object.entries(extraFiles)) {
    writeFileSync(path.join(folder, file), text);
  }
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  return listedProject(page, name);
}

/** Adds a scanned project like `addScannedProject` and selects it in the project list, so that its
 * page with the tabs (overview, scan, exact check, tools) is shown. */
export async function selectScannedProject(
  page: Page,
  harness: Harness,
  name: string,
  source: string,
): Promise<void> {
  const row = await addScannedProject(page, harness, name, source);
  await row.click({ position: { x: 4, y: 4 } });
}

/** Adds a scanned project like `addScannedProject` and opens it (the screens of a project stay shut
 * until one is open); the explorer is shown afterwards. */
export async function openScannedProject(
  page: Page,
  harness: Harness,
  name: string,
  source: string,
) {
  const row = await addScannedProject(page, harness, name, source);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await expect(page.getByRole("tree")).toBeVisible();
}

/** The layer file and the two sources of a small project with a Domain and a Presentation layer. */
function layeredFiles(prefix: string): Record<string, string> {
  return {
    ".codeskimr.toml": [
      `[[layers]]\nname = "Presentation"\nnamespaces = ["${prefix}.Ui"]`,
      `[[layers]]\nname = "Domain"\nnamespaces = ["${prefix}.Domain"]`,
    ].join("\n\n"),
    "Order.cs": `namespace ${prefix}.Domain;\n\npublic class Order\n{\n    public int Total() { return 1; }\n}\n`,
    "OrderView.cs": `namespace ${prefix}.Ui;\n\nusing ${prefix}.Domain;\n\npublic class OrderView\n{\n    public int Show(Order order) { return order.Total(); }\n}\n`,
  };
}

/** Opens the UI (unless `page` shows it already), adds a project with the layers Domain and
 * Presentation as `name` (namespaces `<Name>.Domain` and `<Name>.Ui`), waits for its scan and
 * returns the button that opens it. */
export async function addLayeredProject(page: Page, harness: Harness, name: string) {
  return addProjectFiles(page, harness, name, layeredFiles(name));
}

/** Opens the UI (unless `page` shows it already), adds a project that holds `files` (paths below
 * the project folder, folders are made as needed) as `name` and returns the button that opens it. */
async function addProjectFiles(
  page: Page,
  harness: Harness,
  name: string,
  files: Record<string, string>,
) {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  for (const [file, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(folder, file)), { recursive: true });
    writeFileSync(path.join(folder, file), text);
  }
  if (!page.url().startsWith(harness.url)) {
    const { copy } = keepLaunchFile(await harness.launchFile());
    await page.goto(`file://${copy}`);
  }
  await submitFolder(page, folder);
  return listedProject(page, name);
}

/** The files of a small shop with four layers and several files in each folder (only invented
 * names, ADR 0017): the example of the pictures that need more than one file, such as the code
 * map and the bundled edges. */
function shopFiles(prefix: string): Record<string, string> {
  type Use = [folder: string, type: string];
  const type = (folder: string, name: string, uses: Use[], lines: number) => {
    const checks = Array.from({ length: lines }, (_, i) => `        if (a > ${i}) { a += ${i}; }`);
    const calls = uses.map(([, used]) => `        a += new ${used}().Run(a);`);
    return [
      `namespace ${prefix}.${folder};\n`,
      ...[...new Set(uses.map(([usedFolder]) => usedFolder))].map(
        (usedFolder) => `using ${prefix}.${usedFolder};`,
      ),
      `\npublic class ${name}\n{\n    public int Run(int a)\n    {`,
      ...checks,
      ...calls,
      "        return a;\n    }\n}\n",
    ].join("\n");
  };
  return {
    ".codeskimr.toml": [
      `[[layers]]\nname = "Presentation"\nnamespaces = ["${prefix}.Ui"]`,
      `[[layers]]\nname = "Application"\nnamespaces = ["${prefix}.Application"]`,
      `[[layers]]\nname = "Data"\nnamespaces = ["${prefix}.Data"]`,
      `[[layers]]\nname = "Domain"\nnamespaces = ["${prefix}.Domain"]`,
    ].join("\n\n"),
    "Domain/Order.cs": type("Domain", "Order", [["Domain", "Money"]], 12),
    "Domain/Customer.cs": type("Domain", "Customer", [], 6),
    "Domain/Money.cs": type("Domain", "Money", [], 4),
    "Application/OrderService.cs": type(
      "Application",
      "OrderService",
      [
        ["Domain", "Order"],
        ["Data", "OrderStore"],
      ],
      14,
    ),
    "Application/PricingService.cs": type(
      "Application",
      "PricingService",
      [["Domain", "Money"]],
      8,
    ),
    "Data/OrderStore.cs": type("Data", "OrderStore", [["Domain", "Order"]], 10),
    "Data/CustomerStore.cs": type("Data", "CustomerStore", [["Domain", "Customer"]], 5),
    "Ui/OrderView.cs": type(
      "Ui",
      "OrderView",
      [
        ["Application", "OrderService"],
        ["Domain", "Order"],
      ],
      9,
    ),
    "Ui/CustomerView.cs": type(
      "Ui",
      "CustomerView",
      [
        ["Application", "PricingService"],
        ["Domain", "Customer"],
      ],
      7,
    ),
  };
}

/** Like `addLayeredProject`, with the four layers and nine files of `shopFiles` in four folders. */
export async function addShopProject(page: Page, harness: Harness, name: string) {
  return addProjectFiles(page, harness, name, shopFiles(name));
}

/** From a project row: opens it in the explorer and selects the member `Add` of the type
 * `Calculator` in `namespace` (the project has no layers). */
export async function selectAdd(page: Page, row: Locator, namespace: string): Promise<void> {
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByText(namespace, { exact: true }).click();
  await page.getByText("Calculator", { exact: true }).click();
  await page.getByRole("button", { name: /Add/ }).first().click();
}

/** The test server is a debug build, which misses the speed targets that the status bar names
 * ("Performance: 2 targets missed"). That notice would confuse readers of the manual, so it is made
 * invisible (its place stays) before a screen is taken. */
async function hideDebugBuildNotice(page: Page): Promise<void> {
  await page.evaluate(() => {
    for (const element of document.querySelectorAll("footer *")) {
      if (
        element.children.length === 0 &&
        /^Performance: \d+ targets? missed$/.test(element.textContent ?? "")
      ) {
        (element as HTMLElement).style.visibility = "hidden";
      }
    }
  });
}

/** Attaches the screen to the report and, when `UPDATE_SCREENSHOTS` is set, writes it to `dir` for
 * the review by eye; `clip` keeps one part of the window. */
export async function shot(
  page: Page,
  dir: string,
  name: string,
  info: TestInfo,
  clip?: { x: number; y: number; width: number; height: number },
): Promise<void> {
  // Let the fonts load and two frames paint, so that a head or a cell that has just been laid out
  // is in the picture (a list scrolled into view was shot without its heads once).
  await page.evaluate(() =>
    document.fonts.ready.then(
      () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))),
    ),
  );
  await hideDebugBuildNotice(page);
  const body = await page.screenshot(clip ? { clip } : {});
  await info.attach(name, { body, contentType: "image/png" });
  if (process.env["UPDATE_SCREENSHOTS"]) {
    mkdirSync(dir, { recursive: true });
    writeFileSync(path.join(dir, `${name}.png`), body);
  }
}

/** Lets a test see the stream of events of the page: `onOpen` gets the socket each time the page
 * opens the stream, and the events of the server still go through. */
export async function watchEventStream(
  page: Page,
  onOpen: (socket: WebSocketRoute) => void,
): Promise<void> {
  await page.routeWebSocket("**/api/v1/events", (socket) => {
    onOpen(socket);
    socket.connectToServer();
  });
}

/** One row of the job list as `jobs.list` answers it: a running scan of the browser; `fields` change
 * what differs. */
export function fakeJob(fields: Record<string, unknown>): Record<string, unknown> {
  const started = Number(fields["started_ms"] ?? 0);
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
    started_ms: started,
    updated_ms: started + 9000,
    ended_ms: null,
    code: null,
    snapshot: null,
    cancelable: true,
    ...fields,
  };
}

/** Starts the page in `theme`: the program reads it from the browser storage when it opens. */
export async function setTheme(page: Page, theme: string): Promise<void> {
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
}

/** The themes the screens are shot in. */
export const THEMES = ["hell", "petrol", "dunkel"];

/** Runs a test once in each theme, on a window of 1440 x 900. */
export function inEachTheme(
  title: string,
  body: (page: Page, harness: Harness, info: TestInfo, theme: string) => Promise<void>,
): void {
  for (const theme of THEMES) {
    test(`${title} (${theme})`, async ({ page, harness }, info) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
      await body(page, harness as Harness, info, theme);
    });
  }
}

/** Starts a scan of the open project from the menu of the button "New scan" (ADR 0155). `kind`
 * names the entry: the incremental scan, "Stage 1 only" or "Full scan". */
export async function startScan(page: Page, kind: RegExp = /^Incremental/): Promise<void> {
  await page.getByRole("button", { name: "New scan" }).click();
  await page.getByRole("menuitem", { name: kind }).click();
}

/** Scans the open project again on its tab "Scan" and waits until it can be compared. */
export async function rescanForCompare(page: Page): Promise<void> {
  await showTab(page, "Scan");
  await startScan(page);
  await expect(
    page.getByRole("button", { name: "Compare with current", disabled: false }),
  ).toBeVisible({ timeout: SCAN_MS });
}

/** The handle of the column `name` in a scope (the first one when a screen has two tables). */
export const columnGrip = (scope: Page | Locator, name: string): Locator =>
  scope
    .getByRole("separator", { name: `Change width of column ${name} (drag, or arrow keys)` })
    .first();

/** Drags a column handle by `dx` pixels and returns how much its column grew. */
export async function dragColumn(page: Page, handle: Locator, dx: number): Promise<number> {
  await handle.scrollIntoViewIfNeeded();
  const cell = handle.locator("xpath=..");
  const before = (await cell.boundingBox())?.width ?? 0;
  const box = await handle.boundingBox();
  const x = (box?.x ?? 0) + (box?.width ?? 0) / 2;
  const y = (box?.y ?? 0) + (box?.height ?? 0) / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + dx / 2, y, { steps: 4 });
  await page.mouse.move(x + dx, y, { steps: 4 });
  await page.mouse.up();
  return ((await cell.boundingBox())?.width ?? 0) - before;
}

/** Adds a folder project with two scans: the first of BEFORE, the second of AFTER. */
export async function addTwoScans(
  page: Page,
  harness: Harness,
  name: string,
  sources: { before: string; after: string },
): Promise<void> {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  writeFileSync(path.join(folder, `${name}.cs`), sources.before);
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  const row = await listedProject(page, name);
  writeFileSync(path.join(folder, `${name}.cs`), sources.after);
  await row.click({ position: { x: 4, y: 4 } });
  await rescanForCompare(page);
}
