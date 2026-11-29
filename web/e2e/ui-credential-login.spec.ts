// Signing in to GitHub or GitLab with a device code in the tab "Access" (ADR 0124, mock 46
// variant A). The platform is not reachable from a test, so the waiting screen is shown with
// scripted answers; the failure goes through the real server (nothing listens on the address).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/credential-login/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/credential-login");
const THEMES = ["hell", "petrol", "dunkel"];
let counter = 0;
const SOURCE = "namespace Shop;\npublic class Item {}\n";
const WAITING = {
  id: "work-github",
  state: "waiting",
  user_code: "WDJB-MJHT",
  verification_uri: "https://github.com/login/device",
  remaining_secs: 872,
  error: null,
};

/** Opens the tab "Access" in `theme` and the dialog of the sign-in. */
async function openDialog(page: Page, harness: unknown, theme: string) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
  const added = await addScannedProject(
    page,
    harness as Harness,
    `login${theme}${(counter += 1)}`,
    SOURCE,
  );
  await added.click({ position: { x: 4, y: 4 } });
  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: "Access" }).click();
  await page.getByRole("button", { name: "Sign in with GitHub or GitLab" }).click();
  return page.getByRole("dialog", { name: "Sign in with GitHub or GitLab" });
}

async function fill(dialog: ReturnType<Page["getByRole"]>, host = ""): Promise<void> {
  await dialog.getByLabel("Name of the credential").fill("work-github");
  await dialog.getByLabel("Client ID of the OAuth app").fill("Iv1.8a61f9b3a7aba766");
  await dialog.getByLabel("Address (own servers only)").fill(host);
}

for (const theme of THEMES) {
  test(`shows the form and then the code and the page (${theme})`, async ({
    page,
    harness,
  }, info) => {
    let started = false;
    await page.route("**/api/v1/commands/credentials.login_start", (route) => {
      started = true;
      return route.fulfill({ json: WAITING });
    });
    await page.route("**/api/v1/commands/credentials.login_list", (route) =>
      route.fulfill({ json: started ? [WAITING] : [] }),
    );
    const dialog = await openDialog(page, harness, theme);
    await fill(dialog);
    await shot(page, SHOTS, `ui-form-${theme}`, info);
    await dialog.getByRole("button", { name: "Sign in" }).click();
    // The name of the dialog follows its title, which is now "Waiting for approval".
    const waiting = page.getByRole("dialog", { name: "Waiting for approval" });
    await expect(waiting.getByText("WDJB-MJHT")).toBeVisible();
    await expect(waiting.getByRole("link", { name: "Open page" })).toHaveAttribute(
      "href",
      "https://github.com/login/device",
    );
    await shot(page, SHOTS, `ui-waiting-${theme}`, info);
  });
}

test("names the failure when the platform cannot be reached", async ({ page, harness }) => {
  const dialog = await openDialog(page, harness, "petrol");
  await fill(dialog, "https://127.0.0.1:9");
  await dialog.getByRole("button", { name: "Sign in" }).click();
  await expect(dialog.getByText("The OAuth sign-in did not complete.")).toBeVisible();
  await expect(dialog.getByText("NET-601")).toBeVisible();
});

test("refuses an address that is not https", async ({ page, harness }) => {
  const dialog = await openDialog(page, harness, "petrol");
  await fill(dialog, "http://127.0.0.1:9");
  await dialog.getByRole("button", { name: "Sign in" }).click();
  await expect(dialog.getByText("API-101")).toBeVisible();
});

const ENDINGS = [
  { state: "done", title: "Signed in" },
  { state: "failed", title: "Sign-in failed" },
  { state: "cancelled", title: "Sign-in cancelled" },
];

for (const theme of THEMES) {
  for (const ending of ENDINGS) {
    test(`shows the result ${ending.state} (${theme})`, async ({ page, harness }, info) => {
      const row = { ...WAITING, state: ending.state, user_code: null, verification_uri: null };
      await page.route("**/api/v1/commands/credentials.login_start", (route) =>
        route.fulfill({ json: WAITING }),
      );
      await page.route("**/api/v1/commands/credentials.login_list", (route) =>
        route.fulfill({ json: [row] }),
      );
      const dialog = await openDialog(page, harness, theme);
      await fill(dialog);
      await dialog.getByRole("button", { name: "Sign in" }).click();
      const result = page.getByRole("dialog", { name: ending.title });
      await expect(result).toBeVisible();
      await shot(page, SHOTS, `ui-${ending.state}-${theme}`, info);
    });
  }
}
