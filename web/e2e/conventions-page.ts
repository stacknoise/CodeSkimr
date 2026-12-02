import { addScannedProject, expect, type Harness } from "./fixtures";
import type { Page } from "@playwright/test";

/** The three themes of the screens. */
export const THEMES = ["hell", "petrol", "dunkel"];

/** Starts as a project with the code `source` in the theme and opens its screen "Conventions". */
export async function openConventions(
  page: Page,
  harness: Harness,
  name: string,
  [theme, source]: [string, string],
): Promise<void> {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
  const row = await addScannedProject(page, harness, `${name}${theme}`, source);
  await row.click({ position: { x: 4, y: 4 } });
  await page.getByRole("link", { name: "Conventions", exact: true }).click();
}

/** The C# source of one class whose method `Sum` has `statements` lines, so it is too long. */
export function longSumSource(statements: number): string {
  const lines = Array.from(
    { length: statements },
    (_, index) => `        total += values[${index}];`,
  );
  return [
    "namespace Shop;",
    "public class Long",
    "{",
    "    public int Sum(int[] values)",
    "    {",
    "        var total = 0;",
    ...lines,
    "        return total;",
    "    }",
    "}",
    "",
  ].join("\n");
}

/** Opens the screen "Conventions" like `openConventions`, runs the check and waits for the
 * finding of the too long function. */
export async function openAndCheck(
  page: Page,
  harness: Harness,
  name: string,
  start: [string, string],
): Promise<void> {
  await openConventions(page, harness, name, start);
  await page.getByRole("button", { name: "Check now" }).click();
  await expect(
    page
      .getByRole("table", { name: "Findings of the check" })
      .getByText("CHK-104", { exact: true }),
  ).toBeVisible();
}
