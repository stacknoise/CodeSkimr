// Runs after ui-search.spec.ts and before ui.spec.ts: the worker shares one server. It does not
// need the projects of the specs before it: on an empty data folder the app keeps the dialog "New
// project" open over the status bar, so the test adds a project of its own (#1407).
import { addScannedProject, expect, test, watchPolicy } from "./fixtures";

// The memory shows a thousands separator above 1 000 MB (a comma in English, a dot in German), which the showcase project of the screens
// reaches on a long run of the worker.
test.describe("the status bar", () => {
  test("shows the measured memory and switches the language", async ({ page, harness }) => {
    const violations = await watchPolicy(page);
    await addScannedProject(page, harness, "StatusBar", "public class Bar { }\n");

    const bar = page.getByRole("contentinfo");
    await expect(bar.getByText(/^RAM [\d.,]+ MB$/)).toBeVisible();
    await expect(bar.getByText("Connected")).toBeVisible();

    await bar.getByRole("button", { name: "DE" }).click();
    await expect(bar.getByText(/^RAM [\d.,]+ MB$/)).toBeVisible();
    await expect(bar.getByRole("group", { name: "Sprache" })).toBeVisible();
    await bar.getByRole("button", { name: "EN" }).click();
    await expect(bar.getByRole("group", { name: "Language" })).toBeVisible();
    expect(await violations()).toEqual([]);
  });
});
