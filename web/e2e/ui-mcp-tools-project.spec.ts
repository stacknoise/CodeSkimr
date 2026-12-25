// The tab "MCP" of the project settings (ADR 0295, mock 152): the project refines what the app
// allows. A tool the app switched off is locked in the project, a writing tool needs its own
// "on", and the button resets the project to the values of the app. The server is the real one.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/mcp-tools/.
import { expect, selectScannedProject, setTheme, shot, showTab, test } from "./fixtures";
import { SHOTS, SOURCE, THEMES, VIEWPORT } from "./mcp-tools-shared";

for (const theme of THEMES) {
  test.describe(`the MCP tools of a project (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`refines, is limited by the app and resets, ${theme}`, async ({ page, harness }, info) => {
      await setTheme(page, theme);
      await selectScannedProject(page, harness, `projecttools${theme}`, SOURCE);
      await showTab(page, "MCP");
      await expect(page.getByText(`MCP tools for projecttools${theme}`)).toBeVisible();
      // A tool off, and a writing tool on while its older switch is still off.
      await page.getByRole("switch", { name: "check_rules" }).click();
      await expect(page.getByRole("switch", { name: "check_rules" })).not.toBeChecked();
      await page.getByRole("switch", { name: "sync_explanations" }).click();
      await expect(page.getByText("Older switch off")).toBeVisible();
      await expect(page.getByText(/Together \d+ tools, about [\d,.\s]+ characters/)).toBeVisible();
      // The app switches a tool off: the project sees it locked.
      await page.getByRole("button", { name: "Open the settings of the app" }).click();
      await page.getByRole("switch", { name: "rescan" }).click();
      await page.getByRole("link", { name: "Projects", exact: true }).click();
      await showTab(page, "MCP");
      await expect(page.getByRole("switch", { name: "rescan" })).toBeDisabled();
      await expect(page.getByRole("switch", { name: "rescan" })).not.toBeChecked();
      await shot(page, SHOTS, `ui-mcp-tools-project-${theme}`, info);
      // The list an agent gets, as the preview shows it.
      await page
        .getByRole("heading", { name: /The tool list that an agent gets/ })
        .scrollIntoViewIfNeeded();
      await shot(page, SHOTS, `ui-mcp-tools-preview-${theme}`, info);
      // Back to the values of the app.
      await page.getByRole("button", { name: "Reset to the values of the app" }).click();
      await expect(page.getByRole("switch", { name: "check_rules" })).toBeChecked();
      await expect(page.getByRole("switch", { name: "sync_explanations" })).not.toBeChecked();
      await expect(
        page.getByRole("button", { name: "Reset to the values of the app" }),
      ).toBeDisabled();
      // Leave the app as it was: the switch of the app is shared by the next test.
      await page.getByRole("link", { name: "Settings", exact: true }).click();
      await page.getByRole("switch", { name: "rescan" }).click();
      await expect(page.getByRole("switch", { name: "rescan" })).toBeChecked();
    });
  });
}
