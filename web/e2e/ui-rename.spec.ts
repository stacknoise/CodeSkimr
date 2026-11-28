// The dialog "Check a rename": the code line of every place in the syntax colours, the two lists
// as tables that sort and resize (ADR 0110, issue 780).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/rename/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, openInExplorer, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/rename");
const THEMES = ["hell", "petrol", "dunkel"];
const LONG =
  'OrderService.PlaceOrder(cart, customer, "a very long argument that needs the ellipsis", 1, 2, 3, 4, 5, 6, 7, 8, 9);';
const SOURCE = [
  "namespace Shop;",
  "",
  "public class OrderService",
  "{",
  "    public int PlaceOrder(int cart) { return cart; }",
  "}",
  "",
  "public class Checkout",
  "{",
  "    public int Run(OrderService orders) { return orders.PlaceOrder(1); }",
  `    public int Again(OrderService orders) { return orders.PlaceOrder(2) + ${LONG.length}; }`,
  `    // ${LONG}`,
  "}",
  "",
].join("\n");

/** Opens the explorer of a scanned project in `theme`, at the method `PlaceOrder`. */
async function openMethod(page: Page, harness: Harness, theme: string): Promise<void> {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
  const row = await addScannedProject(page, harness, `rename${theme}`, SOURCE);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByText("Shop", { exact: true }).click();
  await page.getByText("OrderService", { exact: true }).click();
  await page
    .getByRole("button", { name: /PlaceOrder/ })
    .first()
    .click();
}

for (const theme of THEMES) {
  test(`shows the code lines of a rename in sortable tables (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openMethod(page, harness as Harness, theme);
    await page.getByRole("button", { name: "Check a rename…" }).click();
    const dialog = page.getByRole("dialog", { name: "Check a rename" });
    await dialog.getByLabel("New name").fill("SubmitOrder");
    await dialog.getByLabel("New name").press("Enter");
    const places = dialog.getByRole("table", { name: "Code places" });
    await expect(places.getByRole("row")).not.toHaveCount(1);
    await expect(places.getByRole("columnheader", { name: "Code" })).toBeVisible();
    await places.getByRole("button", { name: "File" }).click();
    await expect(places.getByRole("columnheader", { name: /File/ })).toHaveAttribute(
      "aria-sort",
      /ascending|descending/,
    );
    await shot(page, SHOTS, `ui-dialog-${theme}`, info);
  });
}
