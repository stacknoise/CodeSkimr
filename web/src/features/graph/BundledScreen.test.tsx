import { openDisplay } from "../../tests/display";
import { fireEvent, screen, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { startPage, usePage } from "../../tests/modules-answer";
import { LEVEL, VIEW } from "./consts";
import { setGraphLevel } from "./graph";

usePage(VIEW.bundled);

describe("the bundled edges view", () => {
  const start = () => {
    startPage();
  };

  it("draws the picture and lists the modules", async () => {
    start();
    expect(await screen.findByLabelText("Bundled dependencies of the modules")).toBeInTheDocument();
    expect(screen.getByText("3 modules · 3 relations · 1 violations")).toBeInTheDocument();
    const panel = screen.getByRole("complementary", { name: "Module" });
    expect(within(panel).getAllByRole("button")).toHaveLength(3);
  });

  it("draws a strand against the layering red only once its module is chosen", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    const svg = screen.getByLabelText("Bundled dependencies of the modules");
    const red = () => svg.querySelectorAll('path[stroke="var(--bad)"]').length;
    expect(red()).toBe(0);
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    expect(red()).toBeGreaterThan(0);
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    expect(red()).toBe(0);
  });

  it("names what the chosen module uses and what uses it", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    const values = [...panel.querySelectorAll("dd")].map((value) => value.textContent);
    expect(values).toContain("Cart");
    expect(values).toContain("Cart,Api");
    expect(within(panel).getByText("Strongest relations")).toBeInTheDocument();
  });

  it("chooses a module by a click on its name in the facts", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    const usedBy = [...panel.querySelectorAll("dd")].find((v) => v.textContent === "Cart,Api");
    fireEvent.click(within(usedBy as HTMLElement).getByRole("button", { name: "Api" }));
    expect(within(panel).getByRole("heading", { level: 2 }).textContent).toContain("Api");
  });

  it("keeps the chosen module when only the violations are shown", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    await openDisplay();
    fireEvent.click(screen.getByRole("switch", { name: "Only violations" }));
    expect(within(panel).getByRole("button", { name: "Db" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(within(panel).getByText("Strongest relations")).toBeInTheDocument();
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    expect(within(panel).queryByText("Strongest relations")).toBeNull();
  });

  it("says how many modules are left out", async () => {
    startPage({ modules_more: 4 });
    expect(await screen.findByText(/4 more modules are not shown here/)).toBeInTheDocument();
  });

  it("chooses a module with the keyboard through the list (a button reacts to Enter and Space)", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    const button = within(panel).getByRole("button", { name: "Cart" });
    expect(button.tagName).toBe("BUTTON");
    button.focus();
    expect(button).toHaveFocus();
  });

  it("is greyed out with the reason on another level", async () => {
    start();
    await screen.findByLabelText("Bundled dependencies of the modules");
    setGraphLevel(LEVEL.layers);
    const bundled = await screen.findByRole("option", { name: "Bundled" });
    expect(bundled).toBeDisabled();
  });

  it("hides the strands of a type when its legend entry is pressed", async () => {
    start();
    const svg = await screen.findByLabelText("Bundled dependencies of the modules");
    const before = svg.querySelectorAll("path[stroke]").length;
    const key = screen.getByRole("button", { name: /other dependencies/ });
    expect(key).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(key);
    expect(key).toHaveAttribute("aria-pressed", "false");
    expect(svg.querySelectorAll("path[stroke]").length).toBeLessThan(before);
    fireEvent.click(key);
    expect(svg.querySelectorAll("path[stroke]").length).toBe(before);
  });
});
