// A scan that finds files with syntax errors lists them on the tab "Scan" (issue #713, ADR 0122):
// a table that sorts by its columns, and a button per file that shows its first symbol in the
// explorer. The server is the real one; the folder holds one good C# file and two broken ones.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/scan-syntax-errors/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { expect, keepLaunchFile, SCAN_MS, shot, submitFolder, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/scan-syntax-errors");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const GOOD =
  "namespace Demo;\n\npublic class Counter\n{\n    public int Next(int a) { return a + 1; }\n}\n";
const BROKEN = "namespace Demo;\n\npublic class Broken\n{\n    public void Run( {\n}\n";
const BROKEN_TOO =
  "namespace Demo;\n\npublic class Other\n{\n    public int Value( { return 1; }\n    public void Go() { }\n}\n";

for (const theme of THEMES) {
  test.describe(`a scan with syntax errors (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`names the files and opens a symbol in the explorer, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
      const name = `syntax${theme}`;
      const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
      mkdirSync(folder);
      writeFileSync(path.join(folder, "Good.cs"), GOOD);
      writeFileSync(path.join(folder, "Broken.cs"), BROKEN);
      writeFileSync(path.join(folder, "Other.cs"), BROKEN_TOO);
      const { copy } = keepLaunchFile(await harness.launchFile());
      await page.goto(`file://${copy}`);
      await submitFolder(page, folder);
      const card = page.getByRole("region", { name: "Files with syntax errors" });
      await expect(card).toBeVisible({ timeout: SCAN_MS });
      await expect(card).toContainText("Broken.cs");
      await expect(card).toContainText("Other.cs");
      await expect(card).not.toContainText("Good.cs");
      await card.scrollIntoViewIfNeeded();
      await card.getByRole("button", { name: /Lines/ }).click();
      await shot(page, SHOTS, `scan-syntax-errors-${theme}`, info);
      await card
        .getByRole("button", { name: /Demo\./ })
        .first()
        .click();
      await expect(page).toHaveURL(/explorer/);
    });
  });
}
