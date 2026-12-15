// The AI explanation (ADR 0187, mocks 53b/53d/77): the tab "AI explanation" of the settings and the
// view in the explorer. The provider is a local model; the answer of the provider is a stand-in,
// nothing leaves the test. The setting is switched off again at the end, as the worker shares one
// server. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/explain-ai/.
import path from "node:path";
import {
  addScannedProject,
  expect,
  inEachTheme,
  SCAN_MS,
  selectMember,
  shot,
  test,
} from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/explain-ai");
const SOURCE = [
  "namespace Shop;",
  "",
  "public class Basket",
  "{",
  "    private const int Limit = 100;",
  "",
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
const TYPE_EXPLANATION =
  "Basket is the shopping basket: it adds up the prices of its items and holds the highest number of items it may take.";
const LIMIT_EXPLANATION =
  "Limit is a constant of the basket: the highest number of items a basket may hold, set to 100.";
const EXPLANATION =
  "Total adds up all prices of the basket. An empty basket costs nothing, so it returns 0 at once.";

inEachTheme("sets up the AI explanation and shows it", async (page, harness, info, theme) => {
  // A runner under load needs more than the 15 s of an expectation or the 60 s of a test here.
  test.slow();
  const row = await addScannedProject(page, harness, `explainai${theme}`, SOURCE);
  await page.setViewportSize({ width: 1680, height: 900 });

  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: "AI explanation" }).click();
  await page.getByRole("switch", { name: /Allow the AI explanation/ }).check();
  await page.getByRole("combobox", { name: "Provider" }).selectOption("local");
  await page.getByRole("textbox", { name: "Model" }).fill("llama3.2");
  await page.getByRole("textbox", { name: "Address" }).fill("http://127.0.0.1:11434");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved.")).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `settings-${theme}`, info);

  // The provider is a stand-in: the answer of the command is written here, nothing goes out.
  let spoken = EXPLANATION;
  await page.route("**/api/v1/commands/symbols.explain_ai", async (route) => {
    const asked = JSON.parse(route.request().postData() ?? "{}");
    const sent = asked.send === true;
    await route.fulfill({
      json: {
        symbol: asked.symbol,
        name: "Total",
        language: "csharp",
        provider: "local",
        lines: 7,
        chars: 190,
        digest: "0f3a9c",
        sent,
        cached: false,
        cut_off: false,
        running_since_ms: null,
        partial_text: null,
        text: sent ? spoken : null,
        model: sent ? "llama3.2" : null,
      },
    });
  });
  await page.getByRole("link", { name: "Projects" }).click();
  await row.click({ position: { x: 4, y: 4 } });
  await selectMember(page, row, { namespace: "Shop", type: "Basket", member: /Total/ });
  await page.getByRole("tab", { name: "Explanation" }).click();
  await page.getByRole("button", { name: /Choose view/ }).click();
  await page.getByRole("radio", { name: /AI explanation/ }).click();
  if ((await page.getByRole("radio").count()) > 0) {
    await page.keyboard.press("Escape");
  }
  await expect(page.getByText(/Nothing sent yet/)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `preview-${theme}`, info);

  await page.getByRole("button", { name: "Send", exact: true }).click();
  await expect(page.getByText(EXPLANATION)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `answer-${theme}`, info);

  // The same view for a declaration without a body: the explanation works there, the flow diagram
  // and the pseudocode do not (ADR 0228).
  const tree = page.getByRole("tree", { name: "Structure" });
  spoken = TYPE_EXPLANATION;
  await tree.getByText("Basket", { exact: true }).click();
  // The whole type is explained on its own page; the page keeps the tab "Explanation" of the member.
  await expect(page.getByText(/Nothing sent yet/)).toBeVisible({ timeout: SCAN_MS });
  await page.getByRole("button", { name: "Send", exact: true }).click();
  await expect(page.getByText(TYPE_EXPLANATION)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `type-${theme}`, info);
  spoken = LIMIT_EXPLANATION;
  // The page of the type keeps the tab "Explanation" of the member; the table of members is on "Overview".
  await page.getByRole("tab", { name: "Overview" }).click();
  await page.getByRole("button", { name: /Limit/ }).first().click();
  await page.getByRole("tab", { name: "Explanation" }).click();
  // Send only once the preview of this declaration is there, not the one of the method before it.
  await expect(page.getByText(/Nothing sent yet/)).toBeVisible({ timeout: SCAN_MS });
  await page.getByRole("button", { name: "Send", exact: true }).click();
  await expect(page.getByText(LIMIT_EXPLANATION)).toBeVisible({ timeout: SCAN_MS });
  await shot(page, SHOTS, `declaration-${theme}`, info);

  await page.locator('a[aria-label="Settings"]').click();
  await page.getByRole("tab", { name: "AI explanation" }).click();
  await page.getByRole("switch", { name: /Allow the AI explanation/ }).uncheck();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved.")).toBeVisible({ timeout: SCAN_MS });
});
