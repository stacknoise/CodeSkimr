// A scan that ends while the explorer is open shows what it changed, and the marks change no
// layout (ADR 0275): every box of the screen has the same place and size with the marks and with
// the marks switched off by a style. The server is the real one; the tree that the scan "found" is
// the real one with one type changed, one added and one removed.
import type { Page, WebSocketRoute } from "@playwright/test";
import type { Harness } from "./fixtures";
import { mkdtempSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import {
  expect,
  keepLaunchFile,
  listedProject,
  openInExplorer,
  submitFolder,
  test,
  watchEventStream,
} from "./fixtures";

const STEADY = 12;
// Enough types that three marks are not "too many" (a third of the tree), so that single ones show.
const SOURCE = [
  "namespace Demo;",
  "",
  "public class Alpha { public int A() { return 1; } }",
  "public class Beta { public int B() { return 2; } }",
  "public class Gamma { public int C() { return 3; } }",
  ...Array.from(
    { length: STEADY },
    (_, i) => `public class Steady${i} { public int S() { return 1; } }`,
  ),
  "",
].join("\n");
/** Switches the marks off by style: no overlay, no dimming, no dot. */
const MARKS_OFF =
  "[data-mark]{opacity:1!important}[data-mark]::after{display:none!important}[data-change-dot]{display:none!important}";
const NEWER_SNAPSHOT = 99_999;
const GHOST_OFFSET = 1000;

interface Tree {
  snapshot: number;
  layers: { namespaces: { types?: { id: number; name: string; members: number }[] }[] }[];
}

/** The real tree with Alpha changed, a type added and Gamma removed. */
function scanned(tree: Tree): Tree {
  const space = tree.layers.flatMap((layer) => layer.namespaces).find((s) => s.types?.length);
  const types = space?.types ?? [];
  const alpha = types.find((type) => type.name === "Alpha");
  if (alpha) {
    alpha.members += 1;
  }
  types.push({
    id: GHOST_OFFSET,
    name: "Fresh",
    members: 1,
    ...{ kind: "class", language: "csharp" },
  });
  space && (space.types = types.filter((type) => type.name !== "Gamma"));
  tree.snapshot = NEWER_SNAPSHOT;
  return tree;
}

/** Every box of the explorer: tag, place and size. */
async function boxes(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    Array.from(document.querySelectorAll("main *, [role=tree] *")).map((element) => {
      const box = element.getBoundingClientRect();
      return [element.tagName, box.x, box.y, box.width, box.height].join(" ");
    }),
  );
}

/** Adds a folder project and returns its row and the folder, so that a test can edit the files. */
async function addProject(page: Page, harness: Harness, name: string, source: string) {
  const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
  mkdirSync(folder);
  writeFileSync(path.join(folder, `${name}.cs`), source);
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  await submitFolder(page, folder);
  const row = await listedProject(page, name);
  folders.set(name, path.join(folder, `${name}.cs`));
  return row;
}

const folders = new Map<string, string>();
const SETTLE_MS = 300;
const OUTLINE_COMMAND = "/api/v1/commands/explorer.outline";

test.describe("a scan while the explorer is open", () => {
  test("marks what changed and moves nothing", async ({ page, harness }) => {
    let stream: WebSocketRoute | null = null;
    let project = 0;
    let after = false;
    await watchEventStream(page, (socket) => (stream = socket));
    await page.route("**/api/v1/commands/projects.list", async (route) => {
      const response = await route.fetch();
      const rows = (await response.json()) as { id: number; name: string }[];
      project = rows.find((row) => row.name === "livedemo")?.id ?? project;
      await route.fulfill({ response, json: rows });
    });
    await page.route("**/api/v1/commands/explorer.outline", async (route) => {
      const response = await route.fetch();
      const tree = (await response.json()) as Tree;
      await route.fulfill({ response, json: after ? scanned(tree) : tree });
    });
    const row = await addProject(page, harness, "livedemo", SOURCE);
    await row.click({ position: { x: 4, y: 4 } });
    await openInExplorer(page);
    await page.getByText("Demo", { exact: true }).click();
    await expect(page.getByText("Gamma", { exact: true })).toBeVisible();

    after = true;
    (stream as WebSocketRoute | null)?.send(
      JSON.stringify({
        type: "snapshot_created",
        project,
        snapshot: NEWER_SNAPSHOT,
        unchanged: false,
      }),
    );
    await expect(page.locator("[data-mark=changed]")).toHaveCount(1);
    await expect(page.locator("[data-mark=new]")).toHaveCount(1);
    await expect(page.locator("[data-mark=removed]")).toHaveCount(1);
    await expect(page.locator("[data-mark=removed]")).toContainText("Gamma");

    // Stage 2 of the same scan ends later and the tree is read again: the removed type stays.
    const reread = page.waitForResponse((response) => response.url().includes(OUTLINE_COMMAND));
    (stream as WebSocketRoute | null)?.send(
      JSON.stringify({ type: "level2_finished", project, checked: 1, skipped: 0, failed: 0 }),
    );
    await reread;
    // The tree is drawn again after the read; the count is read until it has settled.
    await expect(async () => {
      await expect(page.locator("[data-mark=removed]")).toHaveCount(1);
      await page.waitForTimeout(SETTLE_MS);
      await expect(page.locator("[data-mark=removed]")).toHaveCount(1);
    }).toPass();
    await expect(page.locator("[data-mark=new]")).toHaveCount(1);

    const marked = await boxes(page);
    // A constructed sheet is no inline style, so the content security policy of the page allows it.
    await page.evaluate((css) => {
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(css);
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    }, MARKS_OFF);
    expect(await boxes(page)).toEqual(marked);

    // Clicking a row has seen it: its mark goes, the others stay.
    await page.getByText("Alpha", { exact: true }).click();
    await expect(page.locator("[data-mark=changed]")).toHaveCount(0);
    await expect(page.locator("[data-mark=new]")).toHaveCount(1);
    await page.unrouteAll({ behavior: "ignoreErrors" });
  });

  test("a real scan of an edited file marks it, keeps the selection and moves nothing", async ({
    page,
    harness,
  }) => {
    let project = 0;
    await page.route("**/api/v1/commands/projects.list", async (route) => {
      const response = await route.fetch();
      const rows = (await response.json()) as { id: number; name: string }[];
      project = rows.find((row) => row.name === "liverescan")?.id ?? project;
      await route.fulfill({ response, json: rows });
    });
    const row = await addProject(page, harness, "liverescan", SOURCE);
    await row.click({ position: { x: 4, y: 4 } });
    await openInExplorer(page);
    await page.getByText("Demo", { exact: true }).click();
    await page.getByText("Alpha", { exact: true }).click();
    const source = page.getByRole("region", { name: "Source" });
    await expect(source).toContainText("class Alpha");

    // The file of Alpha is edited; the scan gives its symbols new ids (ADR 0086).
    writeFileSync(
      folders.get("liverescan") ?? "",
      SOURCE.replace("public int A() { return 1; }", "public int A() { return 42; }").replace(
        "public class Gamma { public int C() { return 3; } }",
        "public class Omega { public int O() { return 9; } }",
      ),
    );
    await page.evaluate(async (id) => {
      const token = sessionStorage.getItem("codeskimr.token") ?? "";
      await fetch("/api/v1/commands/projects.rescan", {
        method: "POST",
        headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
        body: JSON.stringify({ project: id, level2: false }),
      });
    }, project);

    await expect(page.locator("[data-mark=new]")).toContainText("Omega");
    await expect(page.locator("[data-mark=removed]")).toContainText("Gamma");
    // Alpha is still the selected type and its code shows the new text without a flash of "loading".
    await expect(source).toContainText("return 42");
    await expect(page.getByRole("heading", { name: "Alpha" })).toBeVisible();
    await expect(page.locator("[data-mark=changed]").first()).toBeVisible();
    await page.unrouteAll({ behavior: "ignoreErrors" });
  });
});
