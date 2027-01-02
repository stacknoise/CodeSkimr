// The screen "Stack trace" (ADR 0311): a pasted .NET stack trace shows its way through a small
// invented shop, in the list and in the diagram by layer, and nothing of the text stays in the
// browser once the screen is left. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/trace.
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import {
  addShopProject,
  expect,
  inEachTheme,
  keepLaunchFile,
  openProjectButton,
  SCAN_MS,
  shot,
  test,
  type Harness,
} from "./fixtures";

const TRACE_PICTURES = path.resolve(import.meta.dirname, "../../docs/screenshots/trace");
const PROJECT = "Shop";
/** How long the list may take to show a project that an earlier test of the file added. */
const LISTED_MS = 4000;
/** Invented build paths: the trace names the files of the machine that built the program. */
const TRACE = [
  "System.InvalidOperationException: Sequence contains no matching element",
  "   at Shop.Domain.Order.Run(Int32 a) in /build/src/Domain/Order.cs:line 20",
  "   at Shop.Application.OrderService.Run(Int32 a) in /build/src/Application/OrderService.cs:line 20",
  "   at Shop.Ui.OrderView.Run(Int32 a) in /build/src/Ui/OrderView.cs:line 22",
  "   at Microsoft.AspNetCore.Mvc.Infrastructure.ActionMethodExecutor.Execute(Object controller)",
].join("\n");
/** A name that only the pasted text holds. */
const MARKER = "Application.OrderService.Run";

/** The button of the shop project: added when the server has none yet (the namespaces of the
 * trace are those of the project name, so it cannot be added twice under another name). */
async function openShop(page: Page, harness: Harness): Promise<Locator> {
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  const open = openProjectButton(page, PROJECT);
  // Once the list is read, it names projects (this or other ones, the server is shared between
  // the tests) or, while it is empty, the window "New project" opens on its own. Both are states,
  // so a failure of the list shows as a timeout here.
  const newWindow = page.getByRole("dialog", { name: "New project" });
  const anyProject = page.getByRole("button", { name: /^Open (?!in explorer)/i });
  await expect(anyProject.first().or(newWindow)).toBeVisible({ timeout: LISTED_MS });
  return (await open.isVisible()) ? open : addShopProject(page, harness, PROJECT);
}

/** Opens the shop project, then the screen, pastes the trace and shows the way. */
async function showTheWay(page: Page, harness: Harness): Promise<void> {
  const open = await openShop(page, harness);
  const link = page.getByRole("link", { name: "Stack trace" });
  // A project that the server remembers is selected already and the link is enabled; else the row
  // is clicked first (unless the explorer button is shown) and the explorer opened.
  const explorer = page.getByRole("button", { name: "Open in explorer" });
  if (!(await link.isEnabled())) {
    if (!(await explorer.isVisible())) {
      await open.click({ position: { x: 4, y: 4 } });
    }
    await explorer.click();
  }
  await link.click();
  await page.getByRole("textbox", { name: "Text of the stack trace" }).fill(TRACE);
  await page.getByRole("button", { name: "Show the way" }).click();
  await expect(page.getByText("From the entry (top) to the failure (bottom)")).toBeVisible({
    timeout: SCAN_MS,
  });
}

inEachTheme("shows the frames of a stack trace", async (page, harness, info, theme) => {
  await showTheWay(page, harness);
  await expect(page.getByLabel("Line of the failure")).toBeVisible({ timeout: SCAN_MS });
  await expect(page.getByText("Called by")).toBeVisible({ timeout: SCAN_MS });
  await shot(page, TRACE_PICTURES, `trace-${theme}`, info);
});

inEachTheme("shows the way of a stack trace by layer", async (page, harness, info, theme) => {
  await showTheWay(page, harness);
  await page.getByRole("button", { name: "Diagram" }).click();
  await expect(page.getByRole("heading", { name: "Domain", exact: true })).toBeVisible({
    timeout: SCAN_MS,
  });
  await shot(page, TRACE_PICTURES, `trace-diagram-${theme}`, info);
});

test("leaves nothing of the pasted text in the browser", async ({ page, harness }) => {
  await showTheWay(page, harness as Harness);
  await page.getByRole("link", { name: "Explorer" }).click();
  await page.getByRole("link", { name: "Stack trace" }).click();
  // The screen forgot the text when it was left.
  await expect(page.getByRole("textbox", { name: "Text of the stack trace" })).toHaveValue("");
  const kept = await page.evaluate(async () => {
    const stores = [localStorage, sessionStorage].flatMap((store) =>
      Object.keys(store).map((key) => `${key}=${store.getItem(key)}`),
    );
    const databases = (await indexedDB.databases()).map((entry) => entry.name ?? "");
    return [...stores, ...databases, location.href, JSON.stringify(history.state)].join("\n");
  });
  expect(kept).not.toContain(MARKER);
  expect(kept).not.toContain("InvalidOperationException");
});
