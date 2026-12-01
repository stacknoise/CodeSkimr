// The tab "Conventions" on the screen "Rules" (ADR 0116, mock 44): the convention check of the
// console for the project folder, with a finding for a function that is too long.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-check/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { openConventions, THEMES } from "./conventions-page";
import { expect, shot, test, type Harness } from "./fixtures";

const FINDINGS = { name: "Findings of the check" };
const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/conventions-check");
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

/** The column "Measured" loads as wide as its longest text: narrower than the path, and the
 * table needs no horizontal scrollbar. */
async function expectMeasureNarrow(page: Page): Promise<void> {
  const widthOf = (name: string) =>
    page
      .getByRole("table", FINDINGS)
      .getByRole("columnheader", { name })
      .evaluate((el) => el.getBoundingClientRect().width);
  expect(await widthOf("Measured")).toBeLessThan(await widthOf("Path"));
}

for (const theme of THEMES) {
  test(`checks the folder and lists the function that is too long (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openConventions(page, harness as Harness, "check", [theme, SOURCE]);
    await expect(page.getByText(/No result yet/)).toBeVisible();
    await page.getByRole("button", { name: "Check now" }).click();
    await expect(
      page.getByRole("table", FINDINGS).getByText("CHK-104", { exact: true }),
    ).toBeVisible();
    await expect(page.getByText(/lines, at most 40/)).toBeVisible();
    await expect(page.getByRole("cell", { name: "Sum", exact: true }).first()).toBeVisible();
    const box = page.getByRole("table", { name: "Findings of the check" }).locator("xpath=..");
    expect(await box.evaluate((el) => el.clientWidth >= el.getBoundingClientRect().width - 2)).toBe(
      true,
    );
    await expectMeasureNarrow(page);
    await page.getByRole("link", { name: "Explorer", exact: true }).click();
    await page.getByRole("link", { name: "Conventions", exact: true }).click();
    await expect(
      page.getByRole("table", FINDINGS).getByText("CHK-104", { exact: true }),
    ).toBeVisible();
    await page.getByRole("table", FINDINGS).getByText("CHK-101", { exact: true }).first().waitFor();
    const label = page.getByRole("table", FINDINGS).getByRole("row", { name: /Label/ });
    await label.locator("summary").evaluate((el) => (el as HTMLElement).click());
    await expect(
      label.getByRole("button", { name: String(LITERAL_LINES[0]), exact: true }),
    ).toBeVisible();
    await shot(page, SHOTS, `ui-conventions-${theme}`, info);
  });
}
