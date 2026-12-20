// The way to a tab of the settings that the e2e specs of the settings share: a project is added
// (the settings link needs a page with a project), the theme is chosen and the tab is opened.
import type { Page } from "@playwright/test";
import { addScannedProject, type Harness } from "./fixtures";

const SOURCE = "namespace Shop;\npublic class Item {}\n";
const VIEWPORT = { width: 1440, height: 900 };
let counter = 0;

/** Opens the tab `tab` of the settings in `theme`, on a project named after `prefix`. */
export async function openSettingsTab(
  page: Page,
  harness: unknown,
  options: { theme: string; prefix: string; tab: string },
): Promise<void> {
  await page.setViewportSize(VIEWPORT);
  await page.addInitScript(
    (value) => localStorage.setItem("codeskimr.theme", value),
    options.theme,
  );
  counter += 1;
  const added = await addScannedProject(
    page,
    harness as Harness,
    `${options.prefix}${options.theme}${counter}`,
    SOURCE,
  );
  await added.click({ position: { x: 4, y: 4 } });
  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: options.tab }).click();
}
