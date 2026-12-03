import { expect, keepLaunchFile, test } from "./fixtures";

for (const theme of ["petrol", "dunkel"]) {
  test(`backdrop ${theme}`, async ({ page, harness }) => {
    test.setTimeout(600_000);
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.addInitScript((n) => localStorage.setItem("codeskimr.theme", n), theme);
    const { copy } = keepLaunchFile(await harness.launchFile());
    await page.goto(`file://${copy}`);
    await page.getByRole("button", { name: "New", exact: true }).first().click();
    await expect(page.getByRole("dialog")).toBeVisible();
    await page.screenshot({ path: `/tmp/shots/backdrop-dialog-${theme}.png` });
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /^Alerts/ }).click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: `/tmp/shots/backdrop-drawer-${theme}.png` });
  });
}
