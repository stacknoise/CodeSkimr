// The releases in the tab Scan (ADR 0290, mocks 146 a and 146 b): "Make release" names a snapshot,
// "Create release scan" scans fully and names the result, the list offers "Compare" against the
// release before, "Take name off" and "Delete" with the typed name. Keyboard paths of blueprint
// 15.4: Tab and Enter in the dialogs, Esc closes them.
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens (1440 x 900, all three themes) to
// docs/screenshots/release-scans/.
import path from "node:path";
import { addTwoScans, expect, inEachTheme, SCAN_MS, shot } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/release-scans");
const BEFORE =
  "namespace Shop;\n\npublic class Basket\n{\n    public int Count() { return 1; }\n}\n";
const AFTER =
  "namespace Shop;\n\npublic class Basket\n{\n    public int Total() { return 2; }\n}\n";

inEachTheme(
  "names a snapshot, scans a release anew and deletes a release by its name",
  async (page, harness, info, theme) => {
    await addTwoScans(page, harness, `releases${theme}`, { before: BEFORE, after: AFTER });
    const snapshots = page.getByRole("region", { name: "Stored snapshots" });
    const releases = page.getByRole("region", { name: "Releases", exact: true });
    await expect(releases.getByText("No data available")).toBeVisible({ timeout: SCAN_MS });

    // "Make release" of the oldest snapshot opens the dialog with "adopt" chosen.
    await snapshots.getByRole("row").last().getByRole("button", { name: "Make release" }).click();
    const dialog = page.getByRole("dialog", { name: "Create release scan" });
    await expect(dialog.getByRole("radio", { name: /Adopt an existing snapshot/ })).toBeChecked();
    await dialog.getByLabel("Name", { exact: true }).fill("v1.0.0");
    await dialog.getByLabel("Note (optional)").fill("First release");
    await shot(page, SHOTS, `release-dialog-${theme}`, info);
    await dialog.getByRole("button", { name: "Create release", exact: true }).click();
    await expect(releases.getByRole("row", { name: /v1\.0\.0/ })).toBeVisible({ timeout: SCAN_MS });

    // "Create release scan" starts a full scan (the default) and names the newest snapshot.
    await page.getByRole("button", { name: "Create release scan", exact: true }).click();
    await expect(dialog.getByRole("radio", { name: /Scan anew and completely/ })).toBeChecked();
    await dialog.getByLabel("Name", { exact: true }).fill("v1.1.0");
    await page.keyboard.press("Enter");
    await expect(releases.getByRole("row", { name: /v1\.1\.0/ })).toBeVisible({ timeout: SCAN_MS });
    await releases.scrollIntoViewIfNeeded();
    await shot(page, SHOTS, `releases-${theme}`, info);

    // The newest release compares with the one before it; the oldest has nothing to compare with.
    await expect(
      releases.getByRole("row", { name: /v1\.0\.0/ }).getByRole("button", { name: "Compare" }),
    ).toBeDisabled();
    await expect(
      releases.getByRole("row", { name: /v1\.1\.0/ }).getByRole("button", { name: "Compare" }),
    ).toBeEnabled();

    // "Compare" opens the view Change: the selectors group the releases above the snapshots.
    await releases
      .getByRole("row", { name: /v1\.1\.0/ })
      .getByRole("button", { name: "Compare" })
      .click();
    const flagged = page.locator('optgroup[label="Releases"] option', { hasText: /v1\.0\.0/ });
    await expect(flagged.first()).toBeAttached({ timeout: SCAN_MS });
    await shot(page, SHOTS, `releases-change-${theme}`, info);
    await page.goBack();
    await expect(releases).toBeVisible({ timeout: SCAN_MS });

    // A name that is taken is refused before a scan starts.
    await page.getByRole("button", { name: "Create release scan", exact: true }).click();
    await dialog.getByLabel("Name", { exact: true }).fill("v1.0.0");
    await dialog.getByRole("button", { name: "Create release", exact: true }).click();
    await expect(dialog.getByRole("alert")).toContainText("Another snapshot of this project");
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);

    // Delete asks for the name; "Take name off" needs no question.
    await releases
      .getByRole("row", { name: /v1\.0\.0/ })
      .getByRole("button", { name: "Delete" })
      .click();
    const question = page.getByRole("dialog", { name: "Delete release v1.0.0" });
    await expect(question.getByRole("button", { name: "Delete", exact: true })).toBeDisabled();
    await question.getByLabel("Name of the release").fill("v1.0.0");
    await question.getByRole("button", { name: "Delete", exact: true }).click();
    await expect(releases.getByRole("row", { name: /v1\.0\.0/ })).toHaveCount(0);
    await releases.getByRole("button", { name: "Take name off" }).click();
    await expect(releases.getByText("No data available")).toBeVisible();
  },
);
