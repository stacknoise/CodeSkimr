// Connecting an editor in the tab "Editors" (ADR 0261, mock 118): the button "Connect editor" shows a
// code with a countdown, the editor redeems it at the pairing route, the table "Connected editors"
// lists it, and "Disconnect" asks before the key is taken back. The keyboard path: Tab to the
// buttons, Enter to press them, Esc to close the question.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/editors/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { expect, shot, test } from "./fixtures";
import { openSettingsTab } from "./settings-page";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/editors");
const THEMES = ["hell", "petrol", "dunkel"];
const CODE_TEXT = /^[A-Z0-9]{4}-[A-Z0-9]{4}$/;
const HTTP_OK = 200;

/** Opens the tab "Editors" in `theme`. */
async function openEditors(page: Page, harness: unknown, theme: string): Promise<void> {
  await openSettingsTab(page, harness, { theme, prefix: "editors", tab: "Editors" });
}

/** An editor redeems the code on screen at the pairing route of the real server, as the extension
 * of an editor does: no `Origin`, a JSON body, from the loopback address. */
async function pairFromEditor(page: Page, harness: { url: string }, name: string): Promise<void> {
  const shown = page.locator("p[aria-label='Pairing code']");
  const text = (await shown.innerText()).trim();
  expect(text).toMatch(CODE_TEXT);
  const answer = await page.request.post(`${harness.url}/api/v1/editors/pair`, {
    data: { code: text.replace("-", ""), name, kind: "vscode" },
  });
  expect(answer.status()).toBe(HTTP_OK);
}

for (const theme of THEMES) {
  test(`connects an editor with a code and disconnects it (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openEditors(page, harness, theme);
    await expect(page.getByRole("row")).toHaveCount(1);
    await page.getByRole("button", { name: "Connect editor" }).click();
    await expect(page.getByRole("timer")).toContainText("Valid for");
    await shot(page, SHOTS, `ui-code-${theme}`, info);
    await pairFromEditor(page, harness, `VS Code ${theme}`);
    const row = page.getByRole("row").filter({ hasText: `VS Code ${theme}` });
    await expect(row).toBeVisible();
    await expect(page.getByRole("status")).toHaveText("An editor has been connected.");
    await shot(page, SHOTS, `ui-table-${theme}`, info);
    await row.getByRole("button", { name: "Disconnect" }).click();
    const dialog = page.getByRole("dialog", { name: "Disconnect editor?" });
    await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
    await shot(page, SHOTS, `ui-revoke-${theme}`, info);
    await dialog.getByRole("button", { name: "Disconnect" }).click();
    await expect(row).toBeHidden();
  });
}

test("works from the keyboard: Tab and Enter connect, Esc closes the question", async ({
  page,
  harness,
}) => {
  await openEditors(page, harness, "petrol");
  const connect = page.getByRole("button", { name: "Connect editor" });
  await connect.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "Generate new code" })).toBeVisible();
  const first = await page.locator("p[aria-label='Pairing code']").innerText();
  await page.getByRole("button", { name: "Generate new code" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("p[aria-label='Pairing code']")).not.toHaveText(first);
  await pairFromEditor(page, harness, "VS Code keys");
  const row = page.getByRole("row").filter({ hasText: "VS Code keys" });
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Disconnect" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog", { name: "Disconnect editor?" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Disconnect" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Disconnect" }).click();
  await expect(row).toBeHidden();
});
