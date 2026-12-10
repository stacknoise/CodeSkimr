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

  it("keeps the level switch in the bar and leads back to the map of the level", async () => {
    start();
    await screen.findByRole("table", { name: "Dependency matrix of the modules" });
    const type = screen.getByRole("button", { name: "Type focus" });
    expect(type).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: "Layers" }));
    await screen.findByLabelText("View");
    expect(screen.queryByRole("table", { name: "Dependency matrix of the modules" })).toBeNull();
  });

  it("has the buttons for all folders in the corner of the grid, with a tooltip", async () => {
    start();
    const grid = await screen.findByRole("table", { name: "Dependency matrix of the modules" });
    const open = within(grid).getByRole("button", { name: "Open all folders" });
    expect(open).toBeDisabled();
    expect(open).toHaveAttribute("title", expect.stringContaining("Group by folders"));
    expect(within(grid).getByRole("button", { name: "Close all folders" })).toBeInTheDocument();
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
    const view = (await screen.findByLabelText("View")) as HTMLSelectElement;
    expect(view.value).toBe(VIEW.map);
  });

  it("leaves the matrix greyed out with the reason on another level", async () => {
    setGraphView(VIEW.map);
    start();
    await screen.findByLabelText("View");
    setGraphLevel(LEVEL.layers);
    const matrix = await screen.findByRole("option", { name: "Matrix" });
    expect(matrix).toBeDisabled();
    expect(matrix).toHaveAttribute("title", expect.stringContaining("Choose the level"));
  });

  describe("for many modules", () => {
    const many = (name: string) => ({
      name,
      layer: "app",
      incoming: 1,
      outgoing: 1,
      stability: 500,
      types: 5,
      files: 1,
      in_cycle: false,
      violations: 0,
    });
    const BIG = {
      links: [
        {
          from: "app.ui.u0",
          to: "app.core.m0",
          count: 3,
          violates_layering: false,
          in_cycle: false,
        },
        {
          from: "app.ui.u1",
          to: "app.core.m1",
          count: 4,
          violates_layering: false,
          in_cycle: false,
        },
      ],
      modules: [
        ...Array.from({ length: 12 }, (_, at) => many(`app.core.m${at}`)),
        ...Array.from({ length: 10 }, (_, at) => many(`app.ui.u${at}`)),
      ],
    };
    const startBig = () => startPage(BIG);

    it("starts with the folders closed, adds up the uses and opens a folder by its head", async () => {
      startBig();
      const grid = await screen.findByRole("table", { name: "Dependency matrix of the modules" });
      expect(within(grid).getAllByRole("row")).toHaveLength(3);
      fireEvent.click(within(grid).getAllByRole("button", { name: /Open the folder app.ui/ })[0]!);
      expect(within(grid).getAllByRole("row").length).toBeGreaterThan(10);
      expect(
        within(grid).getByRole("button", { name: "app.ui.u0 uses app.core: 3" }),
      ).toBeInTheDocument();
    });

    it("lists the pairs behind a folder cell alphabetically, not by their uses", async () => {
      startBig();
      const grid = await screen.findByRole("table");
      fireEvent.click(within(grid).getByRole("button", { name: /^app.ui uses app.core: 7/ }));
      const panel = screen.getByRole("complementary", { name: "Relation" });
      const pairs = within(panel).getAllByText(/→ m\d+: \d+/);
      expect(pairs.map((pair) => pair.textContent)).toEqual(["u0 → m0: 3", "u1 → m1: 4"]);
    });

    it("has heads that a key can reach, and says whether a folder is open", async () => {
      startBig();
      await screen.findByRole("table");
      const head = screen.getAllByRole("button", { name: /Open the folder app.ui/ })[0]!;
      expect(head).toHaveAttribute("aria-expanded", "false");
      head.focus();
      expect(head).toHaveFocus();
      // A native button: Enter and Space press it in a browser, the click stands for both here.
      fireEvent.click(head);
      expect(screen.getAllByRole("button", { name: /Close the folder app.ui/ })[0]).toHaveAttribute(
        "aria-expanded",
        "true",
      );
    });

    it("shows the name and the path apart and puts a module in the focus", async () => {
      startBig();
      await screen.findByRole("table");
      fireEvent.click(screen.getAllByRole("button", { name: /Open the folder app.ui/ })[0]!);
      const head = await screen.findAllByRole("button", { name: "Focus on app.ui.u0" });
      expect(head[0]).toHaveTextContent("u0");
      fireEvent.click(head[0]!);
      expect(await screen.findByText(/2 of 22 modules: app.ui.u0/)).toBeInTheDocument();
      expect(
        screen.queryByRole("button", { name: "Show the whole matrix" }),
      ).not.toBeInTheDocument();
      fireEvent.change(screen.getByRole("combobox", { name: "Show" }), {
        target: { value: "all" },
      });
      expect(screen.queryByText(/of 22 modules: /)).not.toBeInTheDocument();
    });
  });
});
