// The tab "Rules and limits" on the screen "Conventions" (ADR 0134, mock 55, variant A): a
// switch per rule, the dialog of a limit with the preview, and what is saved in the project file.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/conventions-rules/ (`ui-*.png`).
import path from "node:path";
import { openConventions, THEMES } from "./conventions-page";
import { expect, shot, test, type Harness } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/conventions-rules");
const STATEMENTS = 50;
const RULE_COMMAND = "/api/v1/commands/conventions.set";
const SEVERITY_FIELD = "severity";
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
  test(`switches a rule off and changes a limit with a preview (${theme})`, async ({
    page,
    harness,
  }, info) => {
    await openConventions(page, harness as Harness, "limits", [theme, SOURCE]);
    await page.getByRole("tab", { name: "Rules and limits" }).click();
    await expect(page.getByRole("button", { name: "Check now" })).toBeHidden();
    const table = page.getByRole("table", { name: "Rules of the convention check" });
    await expect(table.getByRole("row", { name: /CHK-105/ })).toContainText("15 ");
    await expect(table.getByRole("switch", { name: /CHK-103/ })).toBeDisabled();

    await table.getByRole("switch", { name: "Rule CHK-106 on or off" }).click();
    await expect(table.getByRole("switch", { name: "Rule CHK-106 on or off" })).not.toBeChecked();
    await expect(
      table.getByRole("switch", { name: "Rule CHK-106 (constructors) on or off" }),
    ).not.toBeChecked();

    await page.getByRole("button", { name: "Change the limit of CHK-104" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByRole("textbox").fill("60");
    await expect(dialog.getByRole("status")).toContainText(/finds \d+ instead of \d+/);
    await shot(page, SHOTS, `ui-rules-dialog-${theme}`, info);
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toBeHidden();
    await expect(table.getByRole("row", { name: /CHK-104/ })).toContainText("60 lines");
    await shot(page, SHOTS, `ui-rules-${theme}`, info);

    await page.getByRole("tab", { name: "Check", exact: true }).click();
    await page.getByRole("button", { name: "Check now" }).click();
    await expect(page.getByText(/Not checked by this check.*CHK-106/)).toBeVisible();
  });
}

test("sets the severity of a rule and the check counts it as a warning", async ({
  page,
  harness,
}, info) => {
  await openConventions(page, harness as Harness, "severity", ["hell", SOURCE]);
  await page.getByRole("tab", { name: "Rules and limits" }).click();
  const table = page.getByRole("table", { name: "Rules of the convention check" });
  const choice = table.getByRole("combobox", { name: "Severity of rule CHK-104" });
  await expect(choice).toHaveValue("error");
  // The layer rule can be set like the others; only its switch follows the layers.
  await expect(table.getByRole("combobox", { name: "Severity of rule CHK-103" })).toBeEnabled();
  // The choice writes into the project file after the change; the check must not start before.
  const written = page.waitForResponse(
    (response) =>
      response.request().method() === "POST" &&
      response.url().includes(RULE_COMMAND) &&
      (response.request().postData() ?? "").includes(SEVERITY_FIELD),
  );
  await choice.selectOption("warning");
  await written;
  await expect(choice).toHaveValue("warning");
  await shot(page, SHOTS, "ui-rules-severity-hell", info);

  await page.getByRole("tab", { name: "Check", exact: true }).click();
  await page.getByRole("button", { name: "Check now" }).click();
  const findings = page.getByRole("table", { name: "Findings of the check" });
  await expect(findings.getByText("CHK-104", { exact: true })).toBeVisible();
  await expect(findings.getByText("Warning", { exact: true })).toBeVisible();
  await expect(page.getByText("Warnings").locator("xpath=preceding-sibling::*[1]")).toHaveText("1");
  await shot(page, SHOTS, "ui-check-severity-hell", info);
});
