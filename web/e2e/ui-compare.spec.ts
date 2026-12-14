// The screen "Compare" puts two symbols side by side with the rows of their difference (ADR 0154).
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/symbol-compare/.
import path from "node:path";
import { addScannedProject, expect, inEachTheme, openInExplorer, shot } from "./fixtures";
import { openConventions } from "./conventions-page";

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

  await page.getByRole("button", { name: "Compare" }).click();
  await page.getByRole("dialog").getByRole("combobox").fill("Count");
  await page.getByRole("option", { name: /Count/ }).first().click();

  await expect(page.getByRole("heading", { name: /Total ⇄ .*Count/ }).first()).toBeVisible();
  await expect(page.getByText("Shop.Basket.Total").first()).toBeVisible();
  await expect(page.getByText("Shop.Basket.Count").first()).toBeVisible();
  await shot(page, SHOTS, `ui-compare-${theme}`, info);
});

/** Two methods with the same ten lines of code in different classes, so the check finds CHK-102. */
function copySource(): string {
  const body = (name: string) => [
    `    public int ${name}(int[] values)`,
    "    {",
    "        var total = 0;",
    "        var count = 0;",
    "        foreach (var value in values)",
    "        {",
    "            total += value;",
    "            count += 1;",
    "        }",
    "        return total + count;",
    "    }",
  ];
  return [
    "namespace Shop;",
    "public class Invoice",
    "{",
    ...body("Total"),
    "}",
    "public class Order",
    "{",
    ...body("Sum"),
    "}",
    "",
  ].join("\n");
}

inEachTheme(
  "jumps from a finding of duplicated code into the comparison",
  async (page, harness, info, theme) => {
    await openConventions(page, harness, "copy", [theme, copySource()]);
    await page.getByRole("button", { name: "Check now" }).click();
    const findings = page.getByRole("table", { name: "Findings of the check" });
    await expect(findings.getByText("CHK-102", { exact: true }).first()).toBeVisible();
    await expect(findings.getByRole("button", { name: "Compare" }).first()).toBeEnabled();
    await shot(page, SHOTS, `ui-compare-from-check-${theme}`, info);

    await findings.getByRole("button", { name: "Compare" }).first().click();
    await expect(page.getByRole("heading", { name: /copy.*\.cs:18 ⇄ copy.*\.cs:4/ })).toBeVisible();
    await shot(page, SHOTS, `ui-compare-place-${theme}`, info);
  },
);
