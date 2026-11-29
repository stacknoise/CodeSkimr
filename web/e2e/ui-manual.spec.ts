// The manual that is part of the program (ADR 0127): served by the real server under its strict
// content security policy, so a script or style that the policy blocks fails here.
import { expect, test, watchPolicy } from "./fixtures";

test.describe("the manual in the program", () => {
  test("opens, searches, switches language and theme without a policy violation", async ({
    page,
    harness,
  }) => {
    const violations = await watchPolicy(page);
    await page.goto(`${harness.url}/manual/index.html?lang=en`);

    await expect(page.getByRole("heading", { level: 1 }).first()).toBeVisible();
    const nav = page.getByRole("navigation", { name: "Chapters" });
    await nav.getByRole("link", { name: "Explorer and search" }).click();
    await expect(
      page.getByRole("heading", { level: 1, name: "Explorer and search" }),
    ).toBeVisible();

    await page.getByRole("searchbox").fill("maintainability");
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/#en\//);

    await page.getByRole("button", { name: "DE", exact: true }).click();
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
    await page.getByRole("button", { name: "Dunkel" }).click();
    await expect(page.locator("html")).toHaveAttribute("data-theme", "dunkel");

    const broken = await page.evaluate(
      () =>
        Array.from(document.images).filter(
          (img) => img.offsetParent !== null && img.complete && img.naturalWidth === 0,
        ).length,
    );
    expect(broken).toBe(0);
    expect(await violations()).toEqual([]);
  });
});
