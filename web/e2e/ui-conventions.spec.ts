// The tab "Conventions" on the screen "Rules" (ADR 0116, mock 44): the convention check of the
// console for the project folder, with a finding for a function that is too long.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-check/ (`ui-*.png`).
import path from "node:path";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/conventions-check");
const THEMES = ["hell", "petrol", "dunkel"];
const STATEMENTS = 50;
/** The lines of the three literals of `Label`, counted from 1 (the file has the statements above). */
const LITERAL_LINES = [STATEMENTS + 11, STATEMENTS + 12, STATEMENTS + 13];
const SOURCE = [
  "namespace Shop;",
  "public class Long",
  "{",
  "    public int Sum(int[] values)",
  "    {",
  "        var total = 0;",
  ...Array.from({ length: STATEMENTS }, (_, index) => `        total += values[${index}];`),
  "        return total;",
  "    }",
  "    public string Label(int index)",
  "    {",
  '        var first = "item";',
  '        var second = "-" + index;',
  '        return first + second + "!";',
  "    }",
  "}",
  "",
].join("\n");

for (const theme of THEMES) {
  test(`checks the folder and lists the function that is too long (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
    const row = await addScannedProject(page, harness as Harness, `check${theme}`, SOURCE);
    await row.click({ position: { x: 4, y: 4 } });
    await page.getByRole("link", { name: "Conventions", exact: true }).click();
    await expect(page.getByText(/No result yet/)).toBeVisible();
    await page.getByRole("button", { name: "Check now" }).click();
    await expect(page.getByText("CHK-104", { exact: true })).toBeVisible();
    await expect(page.getByText(/lines, at most 40/)).toBeVisible();
    await expect(page.getByRole("cell", { name: "Sum", exact: true }).first()).toBeVisible();
    const box = page.getByRole("table", { name: /./ }).locator("xpath=..");
    expect(await box.evaluate((el) => el.clientWidth >= el.getBoundingClientRect().width - 2)).toBe(
      true,
    );
    await page.getByRole("link", { name: "Explorer", exact: true }).click();
    await page.getByRole("link", { name: "Conventions", exact: true }).click();
    await expect(page.getByText("CHK-104", { exact: true })).toBeVisible();
    await page.getByText("CHK-101", { exact: true }).first().waitFor();
    const label = page.getByRole("row", { name: /Label/ });
    await label.locator("summary").click();
    await expect(
      label.getByRole("button", { name: String(LITERAL_LINES[0]), exact: true }),
    ).toBeVisible();
    await shot(page, SHOTS, `ui-conventions-${theme}`, info);
  });
}
