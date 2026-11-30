// The manual that is part of the program (ADR 0127): served by the real server under its strict
// content security policy, so a script or style that the policy blocks fails here.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/manual/.
import path from "node:path";
import { expect, keepLaunchFile, shot, test, watchPolicy } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/manual");
const THEMES = ["hell", "petrol", "dunkel"];
const TOP_BAR_HEIGHT = 56;

test.describe("the manual in the program", () => {
  test("opens, searches, switches language and theme without a policy violation", async ({
    page,
    harness,
  }) => {
    const violations = await watchPolicy(page);
    await page.goto(`${harness.url}/manual/index.html?lang=en`);

    await expect(page.getByRole("heading", { level: 1 }).first()).toBeVisible();
    // No control may show the word "undefined" for a text that is missing.
    await expect(page.getByRole("searchbox")).toHaveAttribute("placeholder", "Search ( / )");
    const lost = await page.evaluate(
      () =>
        Array.from(document.querySelectorAll("input, button, [aria-label]")).filter((el) =>
          ["placeholder", "aria-label"].some((name) => el.getAttribute(name) === "undefined"),
        ).length,
    );
    expect(lost).toBe(0);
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
    await expect(page.getByRole("navigation", { name: "Kapitel" })).toBeVisible();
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

  for (const theme of THEMES) {
    test(`shows the page and the button in the top bar (${theme})`, async ({
      page,
      harness,
    }, info) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.addInitScript((name) => localStorage.setItem("codeskimr.theme", name), theme);

      const { copy } = keepLaunchFile(await harness.launchFile());
      await page.goto(`file://${copy}`);
      const help = page.getByRole("link", { name: /Open the manual/ });
      await expect(help).toHaveAttribute("href", "/manual/index.html?lang=en");
      await expect(help).toHaveAttribute("target", "_blank");
      await shot(page, SHOTS, `top-bar-${theme}`, info, {
        x: 0,
        y: 0,
        width: 1440,
        height: TOP_BAR_HEIGHT,
      });

      await page.goto(`${harness.url}/manual/index.html?lang=en#en/explorer`);
      await expect(
        page.getByRole("heading", { level: 1, name: "Explorer and search" }),
      ).toBeVisible();
      await shot(page, SHOTS, `page-${theme}`, info);
    });
  }
});
