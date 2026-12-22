// The tab "Conventions" on the screen "Rules" (ADR 0116, mock 44): the convention check of the
// console for the project folder, with a finding for a function that is too long.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-check/ (`ui-*.png`).
import path from "node:path";
import type { Locator, Page } from "@playwright/test";
import { openConventions, THEMES } from "./conventions-page";
import { dragColumn, expect, shot, test, type Harness } from "./fixtures";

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
      .getByRole("columnheader", { name: new RegExp(`^${name}\\b`) })
      .evaluate((el) => el.getBoundingClientRect().width);
  expect(await widthOf("Measured")).toBeLessThan(await widthOf("File"));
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
    // "Checked at" is centred on the buttons next to it.
    const middle = async (box: Locator) => {
      const rect = await box.boundingBox();
      return (rect?.y ?? 0) + (rect?.height ?? 0) / 2;
    };
    const checked = await middle(page.getByText(/^Checked at /));
    const button = await middle(page.getByRole("button", { name: "Copy as Markdown" }));
    expect(Math.abs(checked - button)).toBeLessThanOrEqual(1);
    await shot(page, SHOTS, `ui-conventions-${theme}`, info);
  });
}

/** What of the first row of the table does not fit its cell, by column: the text of a cell that
 * reaches beyond its box, and whether the table is wider than its frame and then cannot be scrolled
 * sideways (a table that is wider than its frame scrolls, its columns are not squeezed). */
async function overflowOf(page: Page, name: string): Promise<{ cells: number[]; frame: boolean }> {
  return page.getByRole("table", { name }).evaluate((table) => {
    const row = table.querySelector("tbody tr") as HTMLElement;
    const frame = table.parentElement as HTMLElement;
    return {
      cells: Array.from(row.children).map((cell) => cell.scrollWidth - cell.clientWidth),
      frame: frame.scrollWidth > frame.clientWidth && getComputedStyle(frame).overflowX !== "auto",
    };
  });
}

/** The words of the screen that the test looks for, by language of the browser. */
const WORDS = {
  "en-US": {
    page: "Conventions",
    run: "Check now",
    table: FINDINGS.name,
    open: "Open",
    literals: "3 literals",
    one: "1 literals",
  },
  "de-DE": {
    page: "Konventionen",
    run: "Jetzt prüfen",
    table: "Funde der Prüfung",
    open: "Öffnen",
    literals: "3 Literale",
    one: "1 Literale",
  },
};
/** So many folded lines that the arrow line ("1000 lines") is longer than the short measure. */
const MANY_LINES = 1000;

/** Lets the window of findings hold one literal on many lines and nothing else: the folded line is the
 * longest text of the column "Measured" then. */
async function answerWithManyLines(page: Page): Promise<void> {
  await page.route("**/api/v1/commands/conventions.findings", async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.findings = body.findings.filter((finding: { code: string }) => finding.code === "CHK-101");
    for (const finding of body.findings) {
      finding.literals = 1;
      finding.site_lines = Array.from({ length: MANY_LINES }, (_, index) => index + 1);
    }
    await route.fulfill({ response, json: body });
  });
}

for (const [locale, words] of Object.entries(WORDS)) {
  for (const many of [false, true]) {
    const name = many ? "a short measure over many lines" : "the measure of the first literals";
    test(`the column Measured shows its whole text and the button: ${name} (${locale}), before and after a drag`, async ({
      page,
      harness,
    }) => {
      await openConventions(
        page,
        harness as Harness,
        `fit${locale.slice(0, 2)}${many ? "many" : "one"}`,
        ["petrol", SOURCE],
      );
      if (locale === "de-DE") {
        await page.getByRole("button", { name: "DE", exact: true }).click();
      }
      if (many) {
        await answerWithManyLines(page);
      }
      await page.getByRole("button", { name: words.run }).click();
      const table = page.getByRole("table", { name: words.table });
      await table.getByText("CHK-101", { exact: true }).first().waitFor();
      const row = many
        ? table.locator("tbody tr").first()
        : table.getByRole("row", { name: /Label/ });
      const fits = async () => {
        const { cells, frame } = await overflowOf(page, words.table);
        expect(cells.every((extra) => extra <= 0)).toBe(true);
        expect(frame).toBe(false);
        const text = await row.getByText(many ? words.one : words.literals).boundingBox();
        const lines = await row.locator("summary").boundingBox();
        const button = await row.getByRole("button", { name: words.open }).boundingBox();
        expect((text?.x ?? 0) + (text?.width ?? 0)).toBeLessThanOrEqual(button?.x ?? 0);
        expect((lines?.x ?? 0) + (lines?.width ?? 0)).toBeLessThanOrEqual(button?.x ?? 0);
        const oneLine = await row
          .locator("summary")
          .evaluate((el) => parseFloat(getComputedStyle(el).lineHeight) || el.clientHeight);
        expect(lines?.height ?? 0).toBeLessThan(oneLine * 1.5);
      };
      await fits();
      await dragColumn(page, table.getByRole("separator").nth(1), -40);
      await fits();
    });
  }
}
