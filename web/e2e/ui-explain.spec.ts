// The tab "Explanation" of a method shows the flow diagram next to the code (ADR 0158, mock 53).
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/explain/.
import path from "node:path";
import { expect, inEachTheme, selectMember, shot, addScannedProject } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/explain");
const SOURCE = [
  "namespace Shop;",
  "",
  "public class Basket",
  "{",
  "    public int Total(int[] prices)",
  "    {",
  "        if (prices.Length == 0) { return 0; }",
  "        var sum = 0;",
  "        foreach (var price in prices) { sum += price; }",
  "        return sum;",
  "    }",
  "}",
  "",
].join("\n");

inEachTheme("explains a method with a flow diagram", async (page, harness, info, theme) => {
  const row = await addScannedProject(page, harness, `explain${theme}`, SOURCE);
  await selectMember(page, row, { namespace: "Shop", type: "Basket", member: /Total/ });

  // Wide enough that the whole diagram is in the picture, not cut off at the right edge.
  await page.setViewportSize({ width: 1680, height: 900 });
  await page.getByRole("tab", { name: "Explanation" }).click();
  const diagram = page.getByRole("group", { name: /Total/ });
  await expect(diagram).toBeVisible();
  await expect(diagram.locator("[data-node]").first()).toBeVisible();
  await diagram.locator("[data-node]").nth(1).click();
  await expect(page.locator("[data-line][class*='lineOn']").first()).toBeVisible();
  await diagram.evaluate((svg) => svg.parentElement?.scrollTo(0, 0));
  await shot(page, SHOTS, `explain-flow-${theme}`, info);

  await page.getByRole("button", { name: /Choose view/ }).click();
  await expect(page.getByRole("radio")).toHaveCount(2);
  await shot(page, SHOTS, `explain-choose-${theme}`, info);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("radio")).toHaveCount(0);
});
