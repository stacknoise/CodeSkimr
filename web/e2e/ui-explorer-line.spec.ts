// A jump from a list of usages lands on the line of the hit: the explorer marks it with a band.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/explorer-line/.
import path from "node:path";
import { addScannedProject, expect, selectAdd, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/explorer-line");
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = [
  "namespace Demo;",
  "",
  "public class Calculator",
  "{",
  "    public int Add(int a, int b) { return a + b; }",
  "}",
  "",
  "public class Checkout",
  "{",
  "    public int Total(Calculator calculator, int count)",
  "    {",
  "        var total = 0;",
  "        for (var i = 0; i < count; i++)",
  "        {",
  "            total = calculator.Add(total, i);",
  "        }",
  "        if (total < 0)",
  "        {",
  "            total = 0;",
  "        }",
  "        return calculator.Add(total, 2);",
  "    }",
  "}",
  "",
].join("\n");

for (const theme of THEMES) {
  test(`marks the line of a hit after a jump from the usages (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);
    const row = await addScannedProject(page, harness as Harness, `explorerline${theme}`, SOURCE);
    await selectAdd(page, row, "Demo");
    await page.keyboard.press("u");
    await expect(page.getByText("Hits 2")).toBeVisible();

    // The name of the caller leads to the explorer; the line of the hit comes with it.
    await page
      .getByRole("region", { name: "Hits" })
      .getByRole("button", { name: "Total" })
      .first()
      .click();
    const band = page.locator("div[class*=mark]");
    await expect(band).toHaveCount(1);
    await expect(band).toBeVisible();
    // The declaration starts at line 10 and the first hit is line 15: the band is the sixth row.
    await expect
      .poll(() => band.evaluate((el) => (el as HTMLElement).style.getPropertyValue("--mark-index")))
      .toBe("5");
    await shot(page, SHOTS, `line-band-${theme}`, info);
  });
}
