import { render } from "@solidjs/testing-library";
import { setLanguage } from "../shared/i18n/i18n";
import { openProject } from "../shared/project/active";
import { LEVEL } from "../features/graph/consts";
import { resetGraph, setGraphLevel, setGraphView } from "../features/graph/graph";
import { GraphScreen } from "../features/graph/GraphScreen";
import { beforeEach } from "vitest";
import { answer, serve, useServerSession } from "./commands";
import { PROJECT_ROW as ROW } from "./project-row";

const BOX = { width: 160, height: 44, order: 0, types: 5, symbol: null, context: "" };

/** A row of the table of modules, as `graph.modules` answers it. */
const moduleRow = (name: string, layer: string) => ({
  name,
  layer,
  incoming: 1,
  outgoing: 1,
  stability: 500,
  types: 5,
  files: 3,
  in_cycle: false,
  violations: 0,
});

/** The answer of `graph.modules` for three modules: Db uses Cart against the layering. */
export const MODULES = {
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
  modules: [moduleRow("Api", "app"), moduleRow("Cart", "app"), moduleRow("Db", "data")],
  modules_more: 0,
  cycles: [],
  violations: [],
  risks: [],
};

/** Puts the dependencies page on the level "Modules" with the given view, for one project. */
export function prepareView(view: string): void {
  resetGraph();
  setGraphLevel(LEVEL.modules);
  setGraphView(view);
  openProject(1);
  setLanguage("en");
}

/** Serves the answer of `graph.modules` (the default one, with changes) and draws the page. */
export function startPage(changes: Record<string, unknown> = {}): void {
  serve({
    "projects.list": () => answer([ROW]),
    "graph.modules": () => answer({ ...MODULES, ...changes }),
  });
  render(() => <GraphScreen />);
}

/** Called at the top of a test file: starts the session and prepares the page before each test. */
export function usePage(view: string): void {
  useServerSession();
  beforeEach(() => prepareView(view));
}
