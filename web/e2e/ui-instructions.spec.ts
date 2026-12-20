// The screen "Instructions" (ADR 0153, mocks 56 a, 56 d, 57 a, 57 b, 72 a): the list, writing a section,
// the origin, the conflict dialog and deleting. The server is the real one, so the commands of the
// UI (write as a person, delete, the setting) pass the proof of the page for real: the page calls
// its own server from the same origin. `UPDATE_SCREENSHOTS=1` writes the screens to
// docs/screenshots/agent-instructions/.
import type { Page } from "@playwright/test";
import { SHOTS, SOURCE, THEMES, TOKEN_KEY, VIEWPORT } from "./instructions-page";
import { addScannedProject, expect, setTheme, shot, test } from "./fixtures";

const TEXT = "### Order\n\nReserve **before** paying.\n\n- No payment first.";

/** Changes the section "Order" of a project from the page itself, as a second person on another tab
 * would: the calls go to the same server with the same proof of the page. */
async function changeBehindTheEditor(page: Page, name: string): Promise<void> {
  const status = await page.evaluate(
    async ({ key, name, text }) => {
      const token = sessionStorage.getItem(key) ?? "";
      const headers = { Authorization: `Bearer ${token}`, "Content-Type": "application/json" };
      const call = async (command: string, input: unknown) =>
        (
          await fetch(`/api/v1/commands/${command}`, {
            method: "POST",
            headers,
            body: input === undefined ? null : JSON.stringify(input),
          })
        ).json();
      const answer = await call("projects.list", undefined);
      const projects = Array.isArray(answer) ? answer : answer.projects;
      const project = projects.find((one: { name: string }) => one.name === name).id;
      const listed = (await call("instructions.list", { project })).instructions[0];
      const current = (await call("instructions.get", { project, id: listed.id })).instruction;
      const written = await fetch("/api/v1/commands/instructions.write", {
        method: "POST",
        headers,
        body: JSON.stringify({
          project,
          id: current.id,
          title: current.title,
          body: text,
          scope: current.scope,
          visibility: current.visibility,
          base_revision: current.revision,
        }),
      });
      return written.status;
    },
    { key: TOKEN_KEY, name, text: "Reserve before paying.\nRefunds go through Shop.Payment." },
  );
  expect(status).toBe(200);
}

/** Writes the first section through the editor. */
async function writeOrder(page: Page): Promise<void> {
  await page.getByRole("button", { name: "New section" }).click();
  await page.getByLabel("Title", { exact: true }).fill("Order: reserve first");
  await page.getByRole("button", { name: "Module", exact: true }).click();
  await page.getByLabel("Name", { exact: true }).fill("Shop");
  await page.getByLabel("Text (Markdown)").fill(TEXT);
  await page.getByRole("tab", { name: "Preview" }).click();
  await expect(page.getByText("No payment first.")).toBeVisible();
  await page.getByRole("tab", { name: "Write" }).click();
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("heading", { name: "Order: reserve first" })).toBeVisible();
}

for (const theme of THEMES) {
  test.describe(`the instructions (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`writes, reads, shows the origin and deletes, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      await addScannedProject(page, harness, `instr${theme}`, SOURCE);
      await page.getByRole("link", { name: "Instructions", exact: true }).click();
      await expect(page.getByText(/Nothing was written down yet/)).toBeVisible();
      // The agent setting is a command of the UI: it passes the proof of the page.
      await page.getByLabel("Agents may write").selectOption("direct");
      await expect(page.getByText(/without your review/)).toBeVisible();
      await page.getByLabel("Agents may write").selectOption("proposal");
      await expect(page.getByText(/without your review/)).toBeHidden();
      await writeOrder(page);
      await expect(page.getByText("before", { exact: true })).toBeVisible();
      await shot(page, SHOTS, `ui-instructions-read-${theme}`, info);
      await page.getByRole("tab", { name: "Origin" }).click();
      await expect(page.getByText(/a counter for the check/)).toBeVisible();
      await shot(page, SHOTS, `ui-instructions-origin-${theme}`, info);
      await page.getByRole("tab", { name: "Read" }).click();
      // Delete asks first; "Keep" keeps it, "Delete for good" is final.
      await page.getByRole("button", { name: "Delete", exact: true }).click();
      await expect(page.getByRole("alert")).toContainText("for good");
      await page.getByRole("button", { name: "Keep" }).click();
      await expect(page.getByRole("heading", { name: "Order: reserve first" })).toBeVisible();
      await page.getByRole("button", { name: "Delete", exact: true }).click();
      await page.getByRole("button", { name: "Delete for good" }).click();
      await expect(page.getByText(/Nothing was written down yet/)).toBeVisible();
    });

    test(`opens the popup by double click and by the title, ${theme}`, async ({
      page,
      harness,
    }) => {
      await setTheme(page, theme);
      await addScannedProject(page, harness, `popup${theme}`, SOURCE);
      await page.getByRole("link", { name: "Instructions", exact: true }).click();
      await writeOrder(page);
      // Esc closes the popup, and a double click on the row opens it again.
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toBeHidden();
      const row = page.getByRole("row", { name: /Order: reserve first/ });
      await row.dblclick({ position: { x: 600, y: 8 } });
      await expect(page.getByRole("dialog").getByText("before", { exact: true })).toBeVisible();
      // Changes that are not saved are asked about before the popup closes.
      await page.getByRole("tab", { name: "Edit", exact: true }).click();
      await page.getByLabel("Text (Markdown)").fill("Changed text");
      // The draft stays when the tab changes, and the editor is not shown on the other tabs.
      await page.getByRole("tab", { name: "Origin" }).click();
      await expect(page.getByLabel("Text (Markdown)")).toBeHidden();
      await page.getByRole("tab", { name: "Edit", exact: true }).click();
      await expect(page.getByLabel("Text (Markdown)")).toHaveValue("Changed text");
      await page.keyboard.press("Escape");
      await expect(page.getByRole("alert")).toContainText("unsaved changes");
      await page.getByRole("button", { name: "Keep editing" }).click();
      await page.keyboard.press("Escape");
      await page.getByRole("button", { name: "Discard changes" }).click();
      await expect(page.getByRole("dialog")).toBeHidden();
      // The title is the link that opens it; a double click on it must not close it again with the
      // second click, which lands on the scrim.
      await page.getByRole("button", { name: "Order: reserve first" }).dblclick();
      await expect(page.getByRole("dialog")).toBeVisible();
      await page.waitForTimeout(600);
      await expect(page.getByRole("dialog")).toBeVisible();
    });

    test(`asks before it overwrites a change made meanwhile, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      const row = await addScannedProject(page, harness, `conflict${theme}`, SOURCE);
      await expect(row).toBeVisible();
      await page.getByRole("link", { name: "Instructions", exact: true }).click();
      await writeOrder(page);
      await page.getByRole("tab", { name: "Edit", exact: true }).click();
      await page
        .getByLabel("Text (Markdown)")
        .fill("Reserve before paying.\nPartial deliveries too.");
      await changeBehindTheEditor(page, `conflict${theme}`);
      await page.getByRole("button", { name: "Save" }).click();
      const dialog = page.getByRole("dialog", { name: /changed while you edited/ });
      await expect(dialog.getByText("Your version")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Merge" })).toBeDisabled();
      await shot(page, SHOTS, `ui-instructions-conflict-${theme}`, info);
      // Nothing is lost: cancelling leaves the draft in the editor.
      await dialog.getByRole("button", { name: "Cancel" }).click();
      await expect(page.getByLabel("Text (Markdown)")).toHaveValue(/Partial deliveries too/);
      await page.getByRole("button", { name: "Save", exact: true }).click();
      const conflict = page.getByRole("dialog", { name: /changed while you edited/ });
      await conflict.getByRole("button", { name: "Save my version" }).click();
      // The text is in the dialog of the conflict as well, until it has closed: wait for that, so
      // that the text below names one place only.
      await expect(conflict).toBeHidden();
      await expect(page.getByText("Partial deliveries too.")).toBeVisible();
    });
  });
}
