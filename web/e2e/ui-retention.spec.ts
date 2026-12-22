// The section "Kept snapshots" in the settings of the tab Scan (ADR 0133) in the real application:
// it shows the number the project keeps and where it comes from, and its buttons are off with a
// reason while there is nothing to save. `UPDATE_SCREENSHOTS=1` writes the screens (1440 x 900,
// all three themes) to docs/screenshots/kept-scans/.
import path from "node:path";
import { expect, SCAN_MS, selectScannedProject, shot, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/kept-scans");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE =
  "namespace Kept;\n\npublic class Counter\n{\n    public int Next(int a) { return a + 1; }\n}\n";

for (const theme of THEMES) {
  test.describe(`the kept scans of a project (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`the settings show the default and explains the buttons that are off, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
      await selectScannedProject(page, harness, `kept${theme}`, SOURCE);
      await page.getByRole("button", { name: "Settings", exact: true }).click();
      const card = page.getByRole("dialog").getByRole("region", { name: "Kept snapshots" });
      await expect(
        card.getByText(
          /Default of the configuration \(every snapshot is kept until you delete it\)/,
        ),
      ).toBeVisible({
        timeout: SCAN_MS,
      });
      for (const label of ["Keep this many snapshots", "Keep this many last scans in the list"]) {
        const field = card.getByRole("group", { name: label });
        const save = field.getByRole("button", { name: "Save", exact: true });
        await expect(save).toBeDisabled();
        await expect(save).toHaveAttribute("title", /already saved|Enter a number/);
        await expect(field.getByRole("button", { name: "Use the default" })).toBeDisabled();
      }
      await card.scrollIntoViewIfNeeded();
      await shot(page, SHOTS, `kept-scans-${theme}`, info);
    });
  });
}
