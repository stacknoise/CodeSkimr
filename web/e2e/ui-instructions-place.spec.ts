// The instructions of a place in the explorer (ADR 0153, package 5, mock 56 c). The server is the
// real one. The texts are written as a person: a call from the page itself carries its proof.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/agent-instructions/.
import type { Page } from "@playwright/test";
import { SHOTS, THEMES, TOKEN_KEY, VIEWPORT, context } from "./instructions-page";
import { addScannedProject, expect, openInExplorer, setTheme, shot, test } from "./fixtures";

const SOURCE = [
  "namespace Shop.Orders;",
  "",
  "public class OrderService",
  "{",
  "    public void Place() { }",
  "}",
  "",
].join("\n");

/** Writes a section of a person: the call comes from the page, so it carries the proof. */
async function personWrites(
  page: Page,
  project: number,
  section: { title: string; body: string; scope: { kind: string; name?: string } },
): Promise<void> {
  const status = await page.evaluate(
    async ({ key, project, section }) => {
      const response = await fetch("/api/v1/commands/instructions.write", {
        method: "POST",
        headers: {
          Authorization: `Bearer ${sessionStorage.getItem(key) ?? ""}`,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({ project, visibility: "project", ...section }),
      });
      return response.status;
    },
    { key: TOKEN_KEY, project, section },
  );
  expect(status).toBe(200);
}

for (const theme of THEMES) {
  test.describe(`the instructions of a place (1440 x 900, ${theme})`, () => {
    test.use({ viewport: VIEWPORT });

    test(`shows what applies to a type from the inside out, ${theme}`, async ({
      page,
      harness,
    }, info) => {
      const name = `place${theme}`;
      await setTheme(page, theme);
      const row = await addScannedProject(page, harness, name, SOURCE);
      const { project } = await context(page, name);
      await personWrites(page, project, {
        title: "Ordering: reserve first",
        body: "Reserve the stock before the payment.",
        scope: { kind: "symbol", name: "Shop.Orders.OrderService" },
      });
      await personWrites(page, project, {
        title: "Database: only through repositories",
        body: "No module reads a table directly.",
        scope: { kind: "project" },
      });
      await row.click({ position: { x: 4, y: 4 } });
      await openInExplorer(page);
      await page.getByText("Shop", { exact: true }).click();
      await page.getByText("Orders", { exact: true }).click();
      await page.getByText("OrderService", { exact: true }).click();
      await expect(page.getByRole("heading", { name: "OrderService" })).toBeVisible();
      // The dot in the tree: where something is written down, and only there.
      const tree = page.getByRole("tree");
      await expect(tree.getByRole("img", { name: /Instructions are written down/ })).toHaveCount(1);
      await page.getByRole("tab", { name: /Instructions\s*2/ }).click();
      const titles = page.getByRole("heading", { level: 3 });
      await expect(titles).toHaveText([
        "Ordering: reserve first",
        "Database: only through repositories",
      ]);
      await expect(page.getByText("2 apply here")).toBeVisible();
      await shot(page, SHOTS, `ui-instructions-place-${theme}`, info);
      // "New here" leads to the editor, with the symbol as what the section applies to.
      await page.getByRole("button", { name: "New here" }).click();
      await expect(page.getByRole("heading", { name: "New instruction" })).toBeVisible();
      await expect(page.getByPlaceholder(/Symbol, such as/)).toHaveValue(
        "Shop.Orders.OrderService",
      );
    });
  });
}
