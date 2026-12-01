// The window "Suggest layers" (mock 64 A, ADR 0145): a project without layers gets a proposal from
// its measured dependencies, with the text for the project file and what to check. The server is the
// real one. `UPDATE_SCREENSHOTS=1` writes the screens to docs/screenshots/layers-suggest/.
import path from "node:path";
import { addScannedProject, expect, shot, test, THEMES } from "./fixtures";

const SHOTS = path.resolve(import.meta.dirname, "../../docs/screenshots/layers-suggest");
const VIEWPORT = { width: 1440, height: 900 };
const CORE = [
  "using Shop.Billing;",
  "",
  "namespace Shop.Core;",
  "",
  "public class Money",
  "{",
  "    public int Cents() { return 100; }",
  "}",
  "",
  "public class Clock",
  "{",
  "    public int Now() { return 1; }",
  "}",
  "",
  "public class Audit",
  "{",
  "    public int Check() { Invoice invoice = new Invoice(); return invoice.Stamp(); }",
  "}",
  "",
].join("\n");
const BILLING = [
  "using Shop.Core;",
  "",
  "namespace Shop.Billing;",
  "",
  "public class Invoice",
  "{",
  "    public int Total() { Money money = new Money(); Money other = new Money(); return money.Cents() + other.Cents(); }",
  "    public int Stamp() { Clock clock = new Clock(); return clock.Now(); }",
  "}",
  "",
].join("\n");
const WEB = [
  "using Shop.Billing;",
  "",
  "namespace Shop.Web;",
  "",
  "public class Page",
  "{",
  "    public int Show() { Invoice invoice = new Invoice(); return invoice.Total() + invoice.Stamp(); }",
  "}",
  "",
].join("\n");

for (const theme of THEMES) {
  test(`proposes layers from the dependencies (${theme})`, async ({ page, harness }, info) => {
    await page.setViewportSize(VIEWPORT);
    await page.addInitScript((value) => localStorage.setItem("codeskimr.theme", value), theme);
    const name = `suggest${theme}`;
    const row = await addScannedProject(page, harness, name, CORE, {
      "Billing.cs": BILLING,
      "Web.cs": WEB,
    });
    await row.click({ position: { x: 4, y: 4 } });
    await page.getByRole("link", { name: "Layers", exact: true }).click();
    await page.getByRole("button", { name: "Suggest from dependencies …" }).click();
    const dialog = page.getByRole("dialog", { name: "Suggest layers" });
    await expect(dialog.getByRole("rowheader", { name: "layer-1" })).toBeVisible();
    await expect(dialog.getByText(/checked references/)).toBeVisible();
    await shot(page, SHOTS, `layers-suggest-${theme}`, info);
    await dialog.getByRole("button", { name: "Take over into the editor" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByLabel("Name of the layer").first()).toHaveValue("layer-1");
  });
}
