// The screen "Instructions" (ADR 0153, mocks 56 a, 56 d, 57 a, 57 b): the list, writing a section,
// the origin, the conflict dialog and deleting. The server is the real one, so the commands of the
// UI (write as a person, delete, the setting) pass the proof of the page for real: the page calls
// its own server from the same origin. `UPDATE_SCREENSHOTS=1` writes the screens to
// docs/screenshots/agent-instructions/.
import path from "node:path";
import type { Page } from "@playwright/test";
import { addScannedProject, expect, setTheme, shot, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/agent-instructions");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = "namespace Shop;\npublic class Cart {}\n";
const TEXT = "### Order\n\nReserve **before** paying.\n\n- No payment first.";
const TOKEN_KEY = "codeskimr.token";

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
      await page.getByRole("button", { name: "Origin" }).click();
      await expect(page.getByRole("heading", { name: /^Origin:/ })).toBeVisible();
      await expect(page.getByText(/a counter for the check/)).toBeVisible();
      await shot(page, SHOTS, `ui-instructions-origin-${theme}`, info);
      await page.getByRole("button", { name: "Back to the section" }).click();
      // Delete asks first; "Keep" keeps it, "Delete for good" is final.
      await page.getByRole("button", { name: "Delete", exact: true }).click();
      await expect(page.getByRole("alert")).toContainText("for good");
      await page.getByRole("button", { name: "Keep" }).click();
      await expect(page.getByRole("heading", { name: "Order: reserve first" })).toBeVisible();
      await page.getByRole("button", { name: "Delete", exact: true }).click();
      await page.getByRole("button", { name: "Delete for good" }).click();
      await expect(page.getByText(/Nothing was written down yet/)).toBeVisible();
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
      await page.getByRole("button", { name: "Edit", exact: true }).click();
      await page
        .getByLabel("Text (Markdown)")
        .fill("Reserve before paying.\nPartial deliveries too.");
      await changeBehindTheEditor(page, `conflict${theme}`);
      await page.getByRole("button", { name: "Save" }).click();
      const dialog = page.getByRole("dialog");
      await expect(dialog.getByText("Your version")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Merge ..." })).toBeDisabled();
      await shot(page, SHOTS, `ui-instructions-conflict-${theme}`, info);
      // Nothing is lost: cancelling leaves the draft in the editor.
      await dialog.getByRole("button", { name: "Cancel" }).click();
      await expect(page.getByLabel("Text (Markdown)")).toHaveValue(/Partial deliveries too/);
      await page.getByRole("button", { name: "Save" }).click();
      await page.getByRole("dialog").getByRole("button", { name: "Save my version" }).click();
      await expect(page.getByText("Partial deliveries too.")).toBeVisible();
    });
  });
}
