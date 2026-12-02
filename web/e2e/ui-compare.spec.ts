// The screen "Compare" puts two symbols side by side with the rows of their difference (ADR 0154).
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/symbol-compare/.
import path from "node:path";
import { expect, inEachTheme, openInExplorer, shot, addScannedProject } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/symbol-compare");
const SOURCE = [
  "namespace Shop;",
  "",
  "public class Basket",
  "{",
  "    public int Total(int[] prices)",
  "    {",
  "        var sum = 0;",
  "        foreach (var price in prices) { sum += price; }",
  "        return sum;",
  "    }",
  "",
  "    public int Count(int[] prices)",
  "    {",
  "        var sum = 0;",
  "        foreach (var price in prices) { sum += 1; }",
  "        return sum;",
  "    }",
  "}",
  "",
].join("\n");

inEachTheme("compares two members picked in the search", async (page, harness, info, theme) => {
  const row = await addScannedProject(page, harness, `compare${theme}`, SOURCE);
  await row.click({ position: { x: 4, y: 4 } });
  await openInExplorer(page);
  await page.getByText("Shop", { exact: true }).click();
  await page.getByText("Basket", { exact: true }).click();
  await page.getByRole("button", { name: /Total/ }).first().click();

  await page.getByRole("button", { name: "Compare…" }).click();
  await page.getByRole("combobox").fill("Count");
  await page.getByRole("option", { name: /Count/ }).first().click();

  await expect(page.getByRole("heading", { name: /Total ⇄ .*Count/ }).first()).toBeVisible();
  await expect(page.getByText("Shop.Basket.Total").first()).toBeVisible();
  await expect(page.getByText("Shop.Basket.Count").first()).toBeVisible();
  await shot(page, SHOTS, `ui-compare-${theme}`, info);
});
