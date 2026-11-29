// The notice of a failure with its code and the button "Copy details" (ADR 0127, chapter "Error
// codes") in the real application: a folder that does not exist is refused with a coded error.
// `UPDATE_SCREENSHOTS=1` writes the screens (1440 x 900, all three themes) to
// docs/screenshots/errors/ (`details-kopieren-<theme>.png`).
import path from "node:path";
import { expect, keepLaunchFile, setTheme, shot, submitFolder, test } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/errors");
const VIEWPORT = { width: 1440, height: 900 };
const THEMES = ["hell", "petrol", "dunkel"];
const MISSING_FOLDER = "/codeskimr-e2e-no-such-folder";

for (const theme of THEMES) {
  test.describe(`the notice of a failure (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`a refused folder shows its code and a button that copies the details, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      await setTheme(page, theme);
      const { copy } = keepLaunchFile(await harness.launchFile());
      await page.goto(`file://${copy}`);
      await submitFolder(page, MISSING_FOLDER);
      const alert = page.getByRole("alert").first();
      await expect(alert).toBeVisible();
      await expect(alert).toContainText(/[A-Z]{3}-\d{3}/);
      await expect(page.getByRole("button", { name: "Copy details" })).toBeVisible();
      await shot(page, SHOTS, `details-kopieren-${theme}`, info);
    });
  });
}
