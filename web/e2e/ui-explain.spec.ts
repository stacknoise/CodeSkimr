// The tab "Explanation" of a method shows the flow diagram next to the code (ADR 0158, mock 53).
// Runs after the other screens on purpose: the worker shares one server (see projects.spec.ts).
// The screens are taken on the showcase project (showcase.ts), so that the diagram has branches.
// `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/explain/.
import path from "node:path";
import { expect, inEachTheme, shot, test } from "./fixtures";
import { openShowcase, openSymbol, startWithoutProjects } from "./showcase";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/explain");
/** A function of the showcase project with several branches and a loop. */
const EXPLAINED = "compare_symbols";

test("starts the screens without the projects of earlier tests", async ({ harness }) => {
  await startWithoutProjects(harness);
});

inEachTheme("explains a method with a flow diagram", async (page, harness, info, theme) => {
  await openShowcase(page, harness);
  await openSymbol(page, EXPLAINED, EXPLAINED);

  // Wide enough that the whole diagram is in the picture, not cut off at the right edge.
  await page.setViewportSize({ width: 1680, height: 900 });
  await page.getByRole("tab", { name: "Explanation" }).click();
  const diagram = page.getByRole("group", { name: new RegExp(EXPLAINED) });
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
