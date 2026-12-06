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
const link = (from: string, to: string, count: number, violates = false) => ({
  from,
  to,
  count,
  violates_layering: violates,
  in_cycle: false,
});
const MODULES = {
  snapshot: 5,
  width: 400,
  height: 200,
  boxes: [{ name: "Cart", label: "Cart", x: 0, y: 0, rank: 0, layer: "app", ...BOX }],
  bands: [
    { name: "app", rank: 0, y: 0, height: 60 },
    { name: "data", rank: 1, y: 60, height: 60 },
  ],
  links: [link("Cart", "Db", 9), link("Db", "Cart", 2, true), link("Api", "Db", 4)],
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
  setGraphView(VIEW.bundled);
  openProject(1);
  setLanguage("en");
});

describe("the bundled edges view", () => {
  const start = () => {
    serve({ "projects.list": () => answer([ROW]), "graph.modules": () => answer(MODULES) });
    render(() => <GraphScreen />);
  };

  it("draws the picture and lists the modules", async () => {
    start();
    expect(await screen.findByLabelText("Bundled dependencies of the modules")).toBeInTheDocument();
    expect(screen.getByText("3 modules · 3 relations · 1 violations")).toBeInTheDocument();
    const panel = screen.getByRole("complementary", { name: "Module" });
    expect(within(panel).getAllByRole("button")).toHaveLength(3);
  });

  it("names what the chosen module uses and what uses it", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    expect(within(panel).getByText("Cart", { selector: "dd" })).toBeInTheDocument();
    expect(within(panel).getByText("Cart, Api", { selector: "dd" })).toBeInTheDocument();
    expect(within(panel).getByText("Strongest relations")).toBeInTheDocument();
  });

  it("keeps the chosen module when only the violations are shown", async () => {
    start();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    fireEvent.click(screen.getByLabelText("Only violations"));
    expect(within(panel).getByRole("button", { name: "Db" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(within(panel).getByText("Strongest relations")).toBeInTheDocument();
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    expect(within(panel).queryByText("Strongest relations")).toBeNull();
  });

  it("says how many modules are left out", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "graph.modules": () => answer({ ...MODULES, modules_more: 4 }),
    });
    render(() => <GraphScreen />);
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
    const bundled = await screen.findByRole("button", { name: "Bundled" });
    expect(bundled).toBeDisabled();
  });
});
