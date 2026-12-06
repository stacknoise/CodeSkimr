import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { PROJECT_ROW as ROW } from "../../tests/project-row";
import { LEVEL, VIEW } from "./consts";
import { resetGraph, setGraphLevel, setGraphView } from "./graph";
import { GraphScreen } from "./GraphScreen";

const BOX = { width: 160, height: 44, order: 0, types: 5, symbol: null, context: "" };
const module = (name: string, layer: string) => ({
  name,
  layer,
  incoming: 1,
  outgoing: 1,
  stability: 500,
  types: 5,
  in_cycle: false,
  violations: 0,
});
const MODULES = {
  snapshot: 5,
  width: 400,
  height: 200,
  boxes: [
    { name: "Cart", label: "Cart", x: 0, y: 0, rank: 0, layer: "app", ...BOX },
    { name: "Db", label: "Db", x: 200, y: 0, rank: 1, layer: "data", ...BOX },
  ],
  bands: [
    { name: "app", rank: 0, y: 0, height: 60 },
    { name: "data", rank: 1, y: 60, height: 60 },
  ],
  links: [
    { from: "Cart", to: "Db", count: 9, violates_layering: false, in_cycle: false },
    { from: "Db", to: "Cart", count: 2, violates_layering: true, in_cycle: false },
    { from: "Api", to: "Db", count: 4, violates_layering: false, in_cycle: false },
  ],
  modules: [module("Api", "app"), module("Cart", "app"), module("Db", "data")],
  modules_more: 0,
  cycles: [],
  violations: [],
  risks: [],
};

useServerSession();

beforeEach(() => {
  resetGraph();
  setGraphLevel(LEVEL.modules);
  setGraphView(VIEW.matrix);
  openProject(1);
  setLanguage("en");
});

describe("the matrix view", () => {
  const start = () => {
    serve({ "projects.list": () => answer([ROW]), "graph.modules": () => answer(MODULES) });
    render(() => <GraphScreen />);
  };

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
    serve({
      "projects.list": () => answer([ROW]),
      "graph.modules": () => answer({ ...MODULES, modules_more: 7 }),
    });
    render(() => <GraphScreen />);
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
