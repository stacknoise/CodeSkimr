// Connecting an editor in the tab "Editors" (ADR 0261, mock 118): the button "Connect editor" shows a
// code with a countdown, the editor redeems it at the pairing route, the table "Connected editors"
// lists it, and "Disconnect" asks before the key is taken back. The keyboard path: Tab to the
// buttons, Enter to press them, Esc to close the question.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/editors/ (`ui-*.png`).
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/editors");
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = "namespace Shop;\npublic class Item {}\n";
const MS_PER_SECOND = 1000;
const CODE_TEXT = /^[A-Z0-9]{4}-[A-Z0-9]{4}$/;
let counter = 0;

/** Opens the tab "Editors" in `theme`. */
async function openEditors(page: Page, harness: unknown, theme: string): Promise<void> {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
  const added = await addScannedProject(
    page,
    harness as Harness,
    `editors${theme}${(counter += 1)}`,
    SOURCE,
  );
  await added.click({ position: { x: 4, y: 4 } });
  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: "Editors" }).click();
}

/** The editors the scripted list holds; `pairFromEditor` adds one, `editors.revoke` removes one. The
 * code is made by the real server; the redeeming route `POST /api/v1/editors/pair` is not wired in
 * the server of the e2e tests, so the list and the revoke are answered here (the route has its own
 * tests in `crates/server/tests/pairing.rs`). */
interface Fake {
  rows: {
    id: number;
    name: string;
    kind: string;
    host: string;
    created: number;
    last_used: number | null;
  }[];
}

/** Answers `editors.list` and `editors.revoke` from `fake`. */
async function scriptEditors(page: Page, fake: Fake): Promise<void> {
  const body = () => JSON.stringify({ schema: 1, editors: fake.rows });
  await page.route("**/api/v1/commands/editors.list", (route) => route.fulfill({ body: body() }));
  await page.route("**/api/v1/commands/editors.revoke", (route) => {
    const { id } = route.request().postDataJSON() as { id: number };
    fake.rows = fake.rows.filter((row) => row.id !== id);
    return route.fulfill({ body: body() });
  });
}

/** An editor redeems the code on screen. */
function pairFromEditor(page: Page, fake: Fake, name: string): Promise<void> {
  const shown = page.locator("p[aria-label='Pairing code']");
  return shown.innerText().then((text) => {
    expect(text.trim()).toMatch(CODE_TEXT);
    const now = Math.floor(Date.now() / MS_PER_SECOND);
    fake.rows.push({
      id: fake.rows.length + 1,
      name,
      kind: "vscode",
      host: "arbeits-pc",
      created: now,
      last_used: null,
    });
  });
}

for (const theme of THEMES) {
  test(`connects an editor with a code and disconnects it (${theme})`, async ({
    page,
    harness,
  }, info) => {
    const fake: Fake = { rows: [] };
    await scriptEditors(page, fake);
    await openEditors(page, harness, theme);
    await expect(page.getByRole("row")).toHaveCount(1);
    await page.getByRole("button", { name: "Connect editor" }).click();
    await expect(page.getByRole("timer")).toContainText("Valid for");
    await shot(page, SHOTS, `ui-code-${theme}`, info);
    await pairFromEditor(page, fake, `VS Code ${theme}`);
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
  const fake: Fake = { rows: [] };
  await scriptEditors(page, fake);
  await openEditors(page, harness, "petrol");
  const connect = page.getByRole("button", { name: "Connect editor" });
  await connect.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "Generate new code" })).toBeVisible();
  const first = await page.locator("p[aria-label='Pairing code']").innerText();
  await page.getByRole("button", { name: "Generate new code" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("p[aria-label='Pairing code']")).not.toHaveText(first);
  await pairFromEditor(page, fake, "VS Code keys");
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
