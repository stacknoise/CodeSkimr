// The screen "Does this exist already?" (issue #892, mock 48): the questions of the tools
// `find_constants` and `find_similar_code`, with a constant of a scanned project and a function
// that resembles pasted code.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/lookup/ (`ui-*.png`).
import path from "node:path";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/lookup");
const THEMES = ["hell", "petrol", "dunkel"];
const STATEMENTS = 30;
const body = (name: string, variable: string) => [
  `    public int ${name}(int[] values)`,
  "    {",
  `        var ${variable} = 0;`,
  ...Array.from({ length: STATEMENTS }, (_, index) => `        ${variable} += values[${index}];`),
  `        return ${variable};`,
  "    }",
];
const SOURCE = [
  "namespace Shop;",
  "public class Totals",
  "{",
  "    public const int TimeoutSeconds = 30;",
  ...body("Sum", "total"),
  "}",
  "",
].join("\n");
const SNIPPET = body("Add", "sum").join("\n");

for (const theme of THEMES) {
  test(`finds a constant and a similar function (${theme})`, async ({ page, harness }, info) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
    const row = await addScannedProject(page, harness as Harness, `lookup${theme}`, SOURCE);
    await row.click({ position: { x: 4, y: 4 } });
    await page.getByRole("link", { name: "Exists already?", exact: true }).click();
    await page.getByRole("searchbox").fill("timeout");
    await page.getByRole("button", { name: "Search" }).click();
    await expect(page.getByRole("button", { name: "Totals.TimeoutSeconds" })).toBeVisible();
    await expect(page.getByText(/1 constant/)).toBeVisible();
    await expect(page.locator("td code span").first()).toBeVisible();
    await shot(page, SHOTS, `ui-lookup-constants-${theme}`, info);
    await page.getByRole("tab", { name: "Similar code" }).click();
    await page.getByRole("combobox").selectOption("csharp");
    await page.getByRole("textbox").fill(SNIPPET);
    await page.getByRole("button", { name: "Search" }).click();
    await expect(page.getByRole("button", { name: "Totals.Sum" })).toBeVisible();
    await expect(page.locator("pre code span").first()).toBeVisible();
    await shot(page, SHOTS, `ui-lookup-similar-${theme}`, info);
    await page.getByRole("button", { name: "Totals.Sum" }).click();
    await expect(
      page.getByRole("heading", { name: "Explorer" }).or(page.getByText("Sum").first()),
    ).toBeVisible();
  });
}
