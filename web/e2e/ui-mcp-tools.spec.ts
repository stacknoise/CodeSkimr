// The tab "Functions" of the MCP settings (ADR 0295, mock 151): the groups of the tools with a switch
// for the group and one for each tool, folding a group in and out, and the tool of the rules that
// stays on. The server is the real one, so a switch really is stored. `UPDATE_SCREENSHOTS=1` writes
// the screens to docs/screenshots/mcp-tools/.
import path from "node:path";
import { addScannedProject, expect, setTheme, shot, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/mcp-tools");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE = "namespace Shop;\npublic class Cart {}\n";

for (const theme of THEMES) {
  test.describe(`the functions of MCP (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`switches a tool and a group and folds a group, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      await addScannedProject(page, harness, `mcptools${theme}`, SOURCE);
      await page.getByRole("link", { name: "Settings", exact: true }).click();
      await page.getByRole("tab", { name: "MCP", exact: true }).click();
      await page.getByRole("tab", { name: "Functions", exact: true }).click();
      await expect(page.getByText("What agents may do in the whole app")).toBeVisible();
      // The group of reading starts folded in; the tool of the rules stays on, and so does the group.
      await expect(page.getByRole("switch", { name: "get_instructions" })).toHaveCount(0);
      await page.getByRole("button", { name: "Fold out Search and read" }).click();
      await expect(page.getByRole("switch", { name: "get_instructions" })).toBeDisabled();
      await page.getByRole("button", { name: "Fold in Search and read" }).click();
      await expect(page.getByRole("switch", { name: "Search and read" })).toHaveCount(0);
      // One tool off: the count of its group follows and the switch is kept after a reload.
      const rescan = page.getByRole("switch", { name: "rescan" });
      await rescan.click();
      await expect(rescan).not.toBeChecked();
      await expect(page.getByText("4 of 5 on")).toBeVisible();
      await page.reload();
      await page.getByRole("tab", { name: "MCP", exact: true }).click();
      await page.getByRole("tab", { name: "Functions", exact: true }).click();
      await expect(page.getByRole("switch", { name: "rescan" })).not.toBeChecked();
      // A whole group off and on again.
      const writing = page.getByRole("switch", { name: "Write explanations" });
      await writing.click();
      await expect(page.getByRole("switch", { name: "sync_explanations" })).not.toBeChecked();
      await writing.click();
      await expect(page.getByRole("switch", { name: "sync_explanations" })).toBeChecked();
      await page.getByRole("switch", { name: "rescan" }).click();
      await page.getByRole("button", { name: "Fold in Review changes" }).click();
      await expect(page.getByRole("switch", { name: "get_review" })).toHaveCount(0);
      await page
        .getByRole("heading", { name: "What agents may do in the whole app" })
        .scrollIntoViewIfNeeded();
      await shot(page, SHOTS, `ui-mcp-tools-${theme}`, info);
      await page.getByRole("button", { name: "Fold out Review changes" }).click();
      await expect(page.getByRole("switch", { name: "get_review" })).toBeVisible();
    });
  });
}
