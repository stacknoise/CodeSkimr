import { fireEvent, screen, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { startPage, usePage } from "../../tests/modules-answer";
import { LEVEL, VIEW } from "./consts";
import { setGraphLevel, setGraphView } from "./graph";

usePage(VIEW.matrix);

describe("the matrix view", () => {
  const start = () => startPage();

  it("draws a button with the number for every use, the lowest layer first", async () => {
    start();
    const grid = await screen.findByRole("table", { name: "Dependency matrix of the modules" });
    const rows = within(grid).getAllByRole("row");
    expect(within(rows[1]!).getByText("Db")).toBeInTheDocument();
    expect(within(grid).getByRole("button", { name: "Cart uses Db: 9" })).toHaveTextContent("9");
    expect(within(grid).getByRole("button", { name: "Db uses Cart: 2, violation" })).toHaveClass(
      /violation/,
    );
  });

  it("names the relation, its kind and the opposite direction in the panel after a click", async () => {
    start();
    fireEvent.click(await screen.findByRole("button", { name: "Db uses Cart: 2, violation" }));
    const panel = screen.getByRole("complementary", { name: "Relation" });
    expect(within(panel).getByText("Violation")).toBeInTheDocument();
    expect(within(panel).getByText("9")).toBeInTheDocument();
  });

  it("moves the selection with the cursor keys", async () => {
    start();
    const first = await screen.findByRole("button", { name: "Api uses Db: 4" });
    fireEvent.click(first);
    fireEvent.keyDown(first, { key: "ArrowUp" });
    const next = screen.getByRole("button", { name: "Cart uses Db: 9" });
    expect(next).toHaveAttribute("aria-pressed", "true");
  });

  it("names the kind in the label, shows the summary and the violations, and selects a violation", async () => {
    start();
    expect(
      await screen.findByText("3 modules · 3 relations · 1 violations · 0 cycles"),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Db uses Cart: 2, violation" })).toBeInTheDocument();
    const panel = screen.getByRole("complementary", { name: "Relation" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db → Cart" }));
    expect(screen.getByRole("button", { name: "Db uses Cart: 2, violation" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("says how many modules are left out", async () => {
    startPage({ modules_more: 7 });
    expect(await screen.findByText(/7 more modules are not shown here/)).toBeInTheDocument();
  });

  it("shows the map as the chosen view when the matrix is greyed out", async () => {
    start();
    await screen.findByRole("table");
    setGraphLevel(LEVEL.layers);
    const map = await screen.findByRole("button", { name: "Map" });
    expect(map).toHaveAttribute("aria-pressed", "true");
  });

  it("leaves the matrix greyed out with the reason on another level", async () => {
    setGraphView(VIEW.map);
    start();
    await screen.findByRole("group", { name: "View" });
    setGraphLevel(LEVEL.layers);
    const matrix = await screen.findByRole("button", { name: "Matrix" });
    expect(matrix).toBeDisabled();
    expect(matrix).toHaveAttribute("title", expect.stringContaining("Choose the level"));
  });
});
