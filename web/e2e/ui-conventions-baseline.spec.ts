// The baseline of known convention findings on the screen "Conventions" (ADR 0142, mock 65): the
// dialog that writes it, the strip that counts the known findings, the switch that lists them and
// the dialog that lists the entries (ADR 0176, mock 75 C).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-baseline/ (`ui-*.png`).
import path from "node:path";
import { longSumSource, openAndCheck, THEMES } from "./conventions-page";
import { expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/conventions-baseline");
const FINDINGS = { name: "Findings of the check" };
const STATEMENTS = 50;

for (const theme of THEMES) {
  test(`writes the baseline and counts the known findings (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openAndCheck(page, harness as Harness, "baseline", [theme, longSumSource(STATEMENTS)]);
    await expect(page.getByText(/The project has no baseline yet/)).toBeVisible();
    await page.getByRole("button", { name: /Update baseline/ }).click();
    const dialog = page.getByRole("dialog", { name: "Update baseline" });
    await expect(dialog).toBeVisible();
    await shot(page, SHOTS, `ui-baseline-dialog-${theme}`, info);
    await dialog.getByRole("button", { name: "Write baseline" }).click();
    await expect(dialog).toBeHidden();
    await expect(page.getByText(/known findings? (is|are) hidden by the baseline/)).toBeVisible();
    await expect(page.getByRole("table", FINDINGS).getByText("CHK-104")).toHaveCount(0);
    await shot(page, SHOTS, `ui-baseline-${theme}`, info);
    await page.getByRole("switch", { name: "Show known" }).check();
    await expect(
      page.getByRole("table", FINDINGS).getByText("CHK-104", { exact: true }),
    ).toBeVisible();
    await shot(page, SHOTS, `ui-baseline-known-${theme}`, info);
    await page.getByRole("button", { name: /View entries/ }).click();
    const entries = page.getByRole("dialog", { name: "View and edit the baseline" });
    await expect(entries.getByRole("table")).toBeVisible();
    await entries.getByRole("button", { name: "Remove entry" }).first().click();
    await expect(entries.getByText("will be removed").first()).toBeVisible();
    await shot(page, SHOTS, `ui-baseline-entries-${theme}`, info);
    await entries.getByRole("tab", { name: /Rules/ }).click();
    await expect(entries.getByText("The held state of the rules has no entries.")).toBeVisible();
    await entries.getByRole("tab", { name: /Conventions/ }).click();
    await entries.getByRole("button", { name: "Save" }).click();
    await expect(entries).toBeHidden();
    await expect(page.getByText(/1 known finding is hidden by the baseline/)).toBeVisible();
  });
}
