// The baseline of known convention findings on the screen "Conventions" (ADR 0142, mock 65): the
// dialog that writes it, the strip that counts the known findings and the switch that lists them.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-baseline/ (`ui-*.png`).
import path from "node:path";
import { openConventions, THEMES } from "./conventions-page";
import { expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/conventions-baseline");
const FINDINGS = { name: "Findings of the check" };
const STATEMENTS = 50;
const SOURCE = [
  "namespace Shop;",
  "public class Long",
  "{",
  "    public int Sum(int[] values)",
  "    {",
  "        var total = 0;",
  ...Array.from({ length: STATEMENTS }, (_, index) => `        total += values[${index}];`),
  "        return total;",
  "    }",
  "}",
  "",
].join("\n");

for (const theme of THEMES) {
  test(`writes the baseline and counts the known findings (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openConventions(page, harness as Harness, "baseline", [theme, SOURCE]);
    await page.getByRole("button", { name: "Check now" }).click();
    await expect(
      page.getByRole("table", FINDINGS).getByText("CHK-104", { exact: true }),
    ).toBeVisible();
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
  });
}
