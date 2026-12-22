// The import and the export of files (ADR 0153, package 4, mock 59 b). The server is the real one
// and the project is a real folder: the import reads a file of it as a proposal, and the export
// writes only the approved text into it. `UPDATE_SCREENSHOTS=1` writes the screens to
// docs/screenshots/agent-instructions/.
import { readFileSync } from "node:fs";
import path from "node:path";
import type { Page } from "@playwright/test";
import { SHOTS, SOURCE, THEMES, VIEWPORT, context } from "./instructions-page";
import { addScannedProject, expect, setTheme, shot, test } from "./fixtures";

const FILE = "Reserve before paying.\n[click](javascript:alert(1))\n";
const APPROVED = "Names in the domain are German.";

/** A text of a person, written from the page (it passes the proof of the page): approved at once. */
async function personWrites(page: Page, project: number, token: string): Promise<void> {
  const status = await page.evaluate(
    async ({ project, token, body }) => {
      const response = await fetch("/api/v1/commands/instructions.write", {
        method: "POST",
        headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
        body: JSON.stringify({
          project,
          title: "Names",
          body,
          scope: { kind: "project" },
          visibility: "project",
        }),
      });
      return response.status;
    },
    { project, token, body: APPROVED },
  );
  expect(status).toBe(200);
}

for (const theme of THEMES) {
  test.describe(`the import and the export of files (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`imports a file as a proposal and exports only approved text, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      const name = `transfer${theme}`;
      await setTheme(page, theme);
      await addScannedProject(page, harness, name, SOURCE, { "CLAUDE.md": FILE });
      const { project, folder, token } = await context(page, name);
      await personWrites(page, project, token);
      await page.getByRole("link", { name: "Instructions", exact: true }).click();
      await page.getByRole("button", { name: "Import", exact: true }).click();
      const dialog = page.getByRole("dialog");
      await dialog.getByRole("checkbox", { name: /CLAUDE.md/ }).check();
      await expect(dialog.getByText(/only a proposal/)).toBeVisible();
      await shot(page, SHOTS, `ui-instructions-import-${theme}`, info);
      await dialog.getByRole("button", { name: "Import 1 file" }).click();
      await expect(dialog).toBeHidden();
      await page
        .getByRole("table", { name: "Proposals that wait for a decision" })
        .getByText("CLAUDE.md")
        .click();
      await expect(page.getByLabel("Raw text of the proposal")).toContainText(
        "javascript:alert(1)",
      );
      await expect(page.locator("aside a")).toHaveCount(0);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toBeHidden();
      await page.getByRole("button", { name: "Export as Markdown" }).click();
      const exporting = page.getByRole("dialog");
      const submit = exporting.getByRole("button", { name: "Export", exact: true });
      await expect(submit).toBeDisabled();
      await shot(page, SHOTS, `ui-instructions-export-${theme}`, info);
      await exporting.getByRole("checkbox", { name: /Replace the existing file/ }).check();
      await submit.click();
      await expect(exporting.getByText(/CLAUDE.md written with 1 instruction/)).toBeVisible();
      const written = readFileSync(path.join(folder, "CLAUDE.md"), "utf8");
      expect(written).toContain(APPROVED);
      expect(written).not.toContain("javascript:alert(1)");
      expect(written).not.toContain("Reserve before paying.");
    });
  });
}
