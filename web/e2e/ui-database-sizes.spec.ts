// The dialog with the sizes of the tables and indexes of a project file (issue #923, mock 51
// variant B) in the real application: the button "Show breakdown" on the card "Database" opens it,
// the table lists tables and indexes, and Esc closes it. The server is the real one.
// `UPDATE_SCREENSHOTS=1` writes the screens (1440 x 900, all three themes) to
// docs/screenshots/database-sizes/.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import {
  expect,
  keepLaunchFile,
  listedProject,
  SCAN_MS,
  shot,
  submitFolder,
  test,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/database-sizes");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const SOURCE =
  "namespace Sizes;\n\npublic class Counter\n{\n    public int Next(int a) { return a + 1; }\n}\n";

for (const theme of THEMES) {
  test.describe(`the sizes of the project file (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`the dialog lists tables and indexes and Esc closes it, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
      const name = `sizes${theme}`;
      const folder = path.join(mkdtempSync(path.join(tmpdir(), "codeskimr-e2e-")), name);
      mkdirSync(folder);
      writeFileSync(path.join(folder, "Counter.cs"), SOURCE);
      const { copy } = keepLaunchFile(await harness.launchFile());
      await page.goto(`file://${copy}`);
      await submitFolder(page, folder);
      await listedProject(page, name);
      await page.getByRole("button", { name: `Open ${name}` }).click();

      await page.getByRole("tab", { name: "Overview" }).click();
      const open = page.getByRole("button", { name: "Show breakdown" });
      await expect(open).toBeEnabled({ timeout: SCAN_MS });
      await open.click();
      const dialog = page.getByRole("dialog", { name: `Database of "${name}"` });
      await expect(dialog).toBeVisible();
      await expect(dialog.getByRole("table")).toBeVisible();
      await expect(dialog.getByRole("alert")).toHaveCount(0);
      await expect(dialog.getByRole("row")).not.toHaveCount(1);
      await shot(page, SHOTS, `database-sizes-${theme}`, info);
      await page.keyboard.press("Escape");
      await expect(dialog).toHaveCount(0);
    });
  });
}
