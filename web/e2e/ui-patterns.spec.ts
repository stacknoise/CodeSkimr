// The screen "Design patterns" (ADR 0152, mock 69 variant B): a lesson step by step with the
// diagram, the code in three languages and the part to try out. The page needs no project and no
// scan. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/patterns/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { expect, inEachTheme, keepLaunchFile, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/patterns");

/** Opens the page "Design patterns" once the program has logged in. */
async function openPatterns(page: Page, harness: Harness): Promise<void> {
  const { copy } = keepLaunchFile(await harness.launchFile());
  await page.goto(`file://${copy}`);
  // The window "New project" may open on its own and cover the rail, so the page is opened by its
  // address once the login has finished.
  await expect(page.getByRole("navigation", { name: "Views" })).toBeVisible();
  // The rail is shown on the page "Open CodeSkimr again" as well, and the launch code can be used
  // once: a reload before the token is kept ends on that page for good. So the test waits for the
  // token of the tab first.
  await page.waitForFunction(() => sessionStorage.getItem("codeskimr.token") !== null);
  // The page is opened again if a slow runner has not shown it yet.
  const heading = page.getByRole("heading", { name: "Design patterns", level: 1 });
  try {
    await expect(async () => {
      await page.goto(new URL("/patterns", harness.url).href);
      await expect(heading).toBeVisible({ timeout: 5_000 });
    }).toPass({ timeout: 45_000 });
  } catch (error) {
    // The test failed now and then on the CI with the page never showing the heading, and the
    // cause could not be seen. The message says where the page stands, so that the next failure
    // names the cause (window, login or start page).
    const text = await page
      .locator("body")
      .innerText({ timeout: 2_000 })
      .catch(() => "(the text of the page could not be read)");
    throw new Error(`${String(error)}\nAddress: ${page.url()}\nPage: ${text.slice(0, 1500)}`);
  }
}

inEachTheme("walks a lesson and tries the example", async (page, harness, info, theme) => {
  await openPatterns(page, harness);
  // Without a project the page of the places is greyed out in the rail, the catalogue is open.
  await expect(page.getByRole("link", { name: "Patterns in the project" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await expect(page.getByRole("link", { name: "Design patterns" })).not.toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.getByRole("button", { name: "Observer", exact: true }).click();
  await page.getByRole("tab", { name: /Subscribing/ }).click();
  await expect(page.getByText("Step 3 of 5")).toBeVisible();
  // The code is coloured by the server, line by line.
  await expect(page.locator("code span").first()).toBeVisible();
  await page.getByRole("button", { name: "TypeScript" }).click();
  await expect(page.getByText("class EventBus")).toBeVisible();
  await page.getByRole("button", { name: "Run example" }).click();
  await expect(page.getByText(/MailObserver: Mail to customer@example.test/)).toBeVisible();
  await expect(page.getByText("AuditObserver is off and gets nothing")).toBeVisible();
  await shot(page, SHOTS, `ui-patterns-${theme}`, info);
});

// Nothing may jump while the steps are walked, and the chosen lesson carries the bar at its left.
test("keeps the boxes of a lesson at one height and marks the chosen lesson", async ({
  page,
  harness,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openPatterns(page, harness as Harness);
  const chosen = page.getByRole("button", { name: "Adapter", exact: true });
  await chosen.click();
  await expect(chosen).toHaveCSS("box-shadow", /inset/);
  await expect(chosen).toHaveCSS("border-radius", "0px");
  const cards = page.locator("section", {
    has: page.getByRole("group", { name: "Code of the example" }),
  });
  const heights = new Set<string>();
  for (let step = 0; step < 5; step++) {
    const code = await page.getByRole("group", { name: "Code of the example" }).boundingBox();
    const diagram = await page.getByRole("img", { name: "Diagram of the example" }).boundingBox();
    heights.add(`${code?.height} ${diagram?.height} ${(await cards.boundingBox())?.height}`);
    if (step < 4) {
      await page.getByRole("button", { name: "Next" }).click();
    }
  }
  expect([...heights]).toHaveLength(1);
});
