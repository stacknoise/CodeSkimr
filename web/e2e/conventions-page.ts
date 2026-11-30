import { addScannedProject, type Harness } from "./fixtures";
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
