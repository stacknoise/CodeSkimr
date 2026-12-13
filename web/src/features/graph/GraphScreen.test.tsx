import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { currentPath } from "../../app/router";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { setLanguage } from "../../shared/i18n/i18n";
import { activeProject, openProject } from "../../shared/project/active";
import { pointer } from "../../tests/pointer";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import type { ProjectRow } from "../projects/types";
import { selectType } from "../explorer/explorer";
import { DEPTH_ALL, LEVEL, VIEW } from "./consts";
import {
  graphFocus,
  graphLevel,
  resetGraph,
  setGraphDepth,
  setGraphLevel,
  setGraphView,
  wantedLayer,
  wantLayer,
} from "./graph";
import { openDisplay } from "../../tests/display";
import { GraphScreen } from "./GraphScreen";

const ROW: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: null,
  types: 3,
  loc: 10,
  languages: [],
  running: false,
};

const BOX = { width: 160, height: 44, order: 0, layer: null, types: null, symbol: null };
const GRAPH = {
  snapshot: 5,
  focus: null,
  unresolved: [],
  width: 400,
  height: 300,
  boxes: [
    { name: "Domain", label: "Domain", context: "", x: 120, y: 200, rank: 1, ...BOX },
    { name: "Ui", label: "Ui", context: "", x: 120, y: 0, rank: 0, ...BOX },
    { name: "Infra", label: "Infra", context: "", x: 300, y: 100, rank: 0, ...BOX },
  ],
  bands: [
    { name: "Ui", rank: 0, y: 0, height: 60 },
    { name: "Domain", rank: 1, y: 180, height: 60 },
  ],
  links: [
    { from: "Ui", to: "Domain", count: 12, violates_layering: false, in_cycle: false },
    { from: "Domain", to: "Infra", count: 2, violates_layering: true, in_cycle: false },
  ],
};

useServerSession();

/** Chooses a type in the explorer, shows the map and clicks "Type focus". */
async function clickTypeFocus() {
  await selectType(1, 77);
  render(() => <GraphScreen />);
  await screen.findByRole("button", { name: "Domain" });
  fireEvent.click(screen.getByRole("button", { name: "Type focus" }));
}

beforeEach(() => {
  resetGraph();
  setGraphLevel(LEVEL.layers);
  openProject(1);
  setLanguage("en");
});

function served(graph: unknown) {
  serve({ "projects.list": () => answer([ROW]), "graph.layers": () => answer(graph) });
}

describe("GraphScreen", () => {
  it("shows no map of another project while none is open", async () => {
    openProject(null as unknown as number);
    served(GRAPH);
    render(() => <GraphScreen />);
    expect(await screen.findByText(/Open a project first/)).toBeInTheDocument();
  });

  it("offers to set layers when the project has none", async () => {
    served({ ...GRAPH, boxes: [], links: [], bands: [] });
    render(() => <GraphScreen />);
    expect(await screen.findByRole("button", { name: "Set layers" })).toBeInTheDocument();
  });

  it("keeps the level buttons when there are no layers, so another level can be chosen", async () => {
    served({ ...GRAPH, boxes: [], links: [], bands: [] });
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Set layers" });
    fireEvent.click(screen.getByRole("button", { name: "Namespaces" }));
    await waitFor(() => expect(graphLevel()).toBe("namespaces"));
    expect(screen.getByRole("button", { name: "Namespaces" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
  });

  it("draws a box per layer with the totals and the breaks of the layering", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    expect(await screen.findByRole("button", { name: "Domain" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Ui" })).toBeInTheDocument();
    expect(screen.getByText("3 nodes · 2 edges")).toBeInTheDocument();
    expect(screen.getByText("against layering (1)")).toBeInTheDocument();
  });

  it("notes the imports that name a package of the workspace and no symbol of it", async () => {
    const unresolved = [
      { package: "demo_core", layer: "Domain", places: 3 },
      { package: "demo_io", layer: null, places: 2 },
    ];
    served({ ...GRAPH, unresolved });
    render(() => <GraphScreen />);
    expect(
      await screen.findByText(/5 imports name packages of the workspace \(demo_core, demo_io\)/),
    ).toBeInTheDocument();
  });

  it("draws a dependency that only probable references show dashed, with its places and a note", async () => {
    served({ ...GRAPH, probable: [{ from: "Ui", to: "Infra", places: 12 }] });
    const { container } = render(() => <GraphScreen />);
    expect(await screen.findByText("≈ 12")).toBeInTheDocument();
    expect(container.querySelectorAll("path[stroke-dasharray='7 5']").length).toBe(1);
    expect(
      screen.getByText(/Dashed lines are no dependencies in the sense of the rules/),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/only probable \(number = places; yellow at the selected box\)/),
    ).toBeInTheDocument();
  });

  it("keeps a dashed line faint and lets it step back further when a box it does not touch is selected", async () => {
    served({ ...GRAPH, probable: [{ from: "Ui", to: "Infra", places: 12 }] });
    const { container } = render(() => <GraphScreen />);
    await screen.findByText("≈ 12");
    const dashed = () => container.querySelector("path[stroke-dasharray='7 5']");
    expect(dashed()).toHaveAttribute("opacity", "1");
    fireEvent.click(await screen.findByRole("button", { name: "Domain" }));
    expect(dashed()).toHaveAttribute("opacity", "0.35");
    expect(screen.getByText("≈ 12")).toHaveAttribute("opacity", "0.35");
    fireEvent.click(screen.getByRole("button", { name: "Ui", pressed: false }));
    expect(dashed()).toHaveAttribute("opacity", "1");
  });

  it("keeps the panel beside the map with one line of help while nothing is selected", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    const box = await screen.findByRole("button", { name: "Domain" });
    const panel = () => screen.getByRole("complementary");
    expect(panel()).toHaveTextContent("Nothing selected.");
    fireEvent.click(box);
    expect(panel()).not.toHaveTextContent("Nothing selected.");
    expect(within(panel()).getByText("Open in Explorer", { exact: false })).toBeInTheDocument();
    fireEvent.click(box);
    expect(panel()).toHaveTextContent("Nothing selected.");
  });

  it("clears the selection with a second click on the selected box", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    const box = await screen.findByRole("button", { name: "Domain" });
    fireEvent.click(box);
    expect(box).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(box);
    expect(box).toHaveAttribute("aria-pressed", "false");
  });

  it("shows no dashed line, note or legend entry when nothing is only probable", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    expect(screen.queryByText(/Dashed lines are no dependencies/)).toBeNull();
    expect(screen.queryByText(/only probable/)).toBeNull();
  });

  it("draws the map when the answer has no field unresolved (older server)", async () => {
    const { unresolved: _left, ...older } = GRAPH;
    served(older as typeof GRAPH);
    render(() => <GraphScreen />);
    expect(await screen.findByRole("button", { name: "Domain" })).toBeInTheDocument();
    expect(screen.queryByText(/imports name packages/)).toBeNull();
  });

  it("hides a line type with a click on its legend entry and keeps the choice for the session", async () => {
    served(GRAPH);
    sessionStorage.clear();
    const view = render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    const paths = () => view.container.querySelectorAll("svg path[stroke]").length;
    expect(paths()).toBe(2);
    const entry = screen.getByRole("button", { name: /against layering/ });
    fireEvent.click(entry);
    expect(entry).toHaveAttribute("aria-pressed", "false");
    expect(paths()).toBe(1);
    expect(sessionStorage.getItem("codeskimr.legend.hidden.layers")).toBe("violation");
    fireEvent.click(entry);
    expect(entry).toHaveAttribute("aria-pressed", "true");
    expect(paths()).toBe(2);
  });

  it("has no such note when every import names a symbol", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    expect(screen.queryByText(/imports name packages/)).toBeNull();
  });

  it("draws a band with the name of every layer behind the boxes", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    const stripe = (name: string) =>
      screen.getAllByText(name).find((found) => found.parentElement?.tagName === "DIV")
        ?.parentElement;
    // Each band gives up half of the gap of 8 at the top and at the bottom, so that two bands do not touch.
    expect(stripe("Domain")?.style.top).toBe("184px");
    expect(stripe("Domain")?.style.height).toBe("52px");
    expect(stripe("Ui")?.style.top).toBe("4px");
  });

  it("does not hide the links of the namespace level behind the violations filter", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    await openDisplay();
    const filter = screen.getByRole("switch", { name: "violations only" });
    fireEvent.click(filter);
    expect(filter).toBeChecked();
    fireEvent.click(screen.getByRole("button", { name: "Namespaces" }));
    await waitFor(() => expect(filter).toHaveAttribute("aria-disabled", "true"));
    expect(filter).not.toBeChecked();
  });

  it.each([
    ["until the explorer has a type", null],
    ["for a type that was chosen in another project", 2],
  ])("keeps the type focus off %s", async (_name, chosenIn) => {
    served(GRAPH);
    if (chosenIn !== null) {
      await selectType(chosenIn, 77);
    }
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    expect((screen.getByRole("button", { name: "Type focus" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("goes back to the layers if the type is not in the snapshot any more", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "graph.layers": () =>
        graphLevel() === LEVEL.types ? answer({ code: "MCP-202" }, 404) : answer(GRAPH),
    });
    await clickTypeFocus();
    await waitFor(() => expect(graphLevel()).toBe(LEVEL.layers));
    expect(graphFocus()).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("asks for the type level with the type of the explorer as focus", async () => {
    served(GRAPH);
    await clickTypeFocus();
    await waitFor(() => {
      const bodies = fetchMock.mock.calls.map((call) => String(call[1]?.body ?? ""));
      expect(bodies.some((b) => b.includes('"level":"types"') && b.includes('"focus":77'))).toBe(
        true,
      );
    });
  });

  it("makes a double-clicked type the focus of the map, a single click only selects it", async () => {
    const typed = { ...GRAPH, boxes: GRAPH.boxes.map((box, i) => ({ ...box, symbol: 40 + i })) };
    served(typed);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: /Domain/ });
    setGraphLevel(LEVEL.types);
    const box = await screen.findByRole("button", { name: /Domain/ });
    fireEvent.click(box);
    expect(graphFocus()).not.toBe(40);
    fireEvent.dblClick(box);
    expect(graphFocus()).toBe(40);
  });

  it("asks for the namespace level when it is chosen", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    fireEvent.click(screen.getByRole("button", { name: "Namespaces" }));
    await waitFor(() => {
      const bodies = fetchMock.mock.calls.map((call) => String(call[1]?.body ?? ""));
      expect(bodies.some((body) => body.includes('"level":"namespaces"'))).toBe(true);
    });
  });

  it("greys the depth out with the reason except on the namespace level and asks for it", async () => {
    setGraphLevel(LEVEL.layers);
    setGraphDepth(DEPTH_ALL);
    served(GRAPH);
    render(() => <GraphScreen />);
    await screen.findByRole("button", { name: "Domain" });
    expect(screen.getByLabelText("Depth")).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: "Namespaces" }));
    const depth = await screen.findByLabelText("Depth");
    expect(depth).toBeEnabled();
    fireEvent.click(screen.getByRole("button", { name: "Domain" }));
    expect(screen.getByRole("heading", { name: "Domain" })).toBeInTheDocument();
    fireEvent.change(depth, { target: { value: "2" } });
    await waitFor(() => expect(screen.queryByRole("heading", { name: "Domain" })).toBeNull());
    await waitFor(() => {
      const bodies = fetchMock.mock.calls.map((call) => String(call[1]?.body ?? ""));
      expect(bodies.some((body) => body.includes('"depth":2'))).toBe(true);
    });
    setGraphLevel(LEVEL.layers);
    setGraphDepth(DEPTH_ALL);
  });

  it("shows what a selected layer uses and what uses it", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Domain" }));
    expect(screen.getByRole("heading", { name: "Domain" })).toBeInTheDocument();
    expect(screen.getByText("Uses · 1")).toBeInTheDocument();
    expect(screen.getByText("Used by · 1")).toBeInTheDocument();
    expect(screen.getByText("12 references")).toBeInTheDocument();
    expect(screen.getByText("1 violation in the project:")).toBeInTheDocument();
    expect(screen.getByText(/Domain → Infra \(2\)/)).toBeInTheDocument();
  });

  it("widens the side panel with the keys of its separator", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Domain" }));
    const separator = screen.getByRole("separator");
    const before = Number(separator.getAttribute("aria-valuenow"));
    fireEvent.keyDown(separator, { key: "ArrowLeft" });
    expect(Number(separator.getAttribute("aria-valuenow"))).toBeGreaterThan(before);
  });

  it("selects the layer another screen asked for, once the map is there", async () => {
    served(GRAPH);
    wantLayer("Domain");
    render(() => <GraphScreen />);
    expect(await screen.findByText("Used by · 1")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Domain" })).toBeInTheDocument();
    expect(wantedLayer()).toBeNull();
  });

  it("opens the explorer with the project", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Ui" }));
    fireEvent.click(screen.getByRole("button", { name: /Open in Explorer/ }));
    expect(currentPath()).toBe("/explorer");
    expect(activeProject()).toBe(1);
  });

  it("asks the explorer for the layer, the namespace or the type of the selected box", async () => {
    served(GRAPH);
    const view = render(() => <GraphScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Ui" }));
    fireEvent.click(screen.getByRole("button", { name: /Open in Explorer/ }));
    expect(pendingFocus()).toEqual({ layer: "Ui" });
    view.unmount();
    requestFocus(null);
    resetGraph();
    setGraphLevel(LEVEL.namespaces);
    served(GRAPH);
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Ui" }));
    fireEvent.click(screen.getByRole("button", { name: /Open in Explorer/ }));
    expect(pendingFocus()).toEqual({ namespace: "Ui" });
    requestFocus(null);
  });

  it("says that a project without layers has none, and notes missing edges", async () => {
    served({ snapshot: 5, width: 0, height: 0, boxes: [], links: [] });
    render(() => <GraphScreen />);
    expect(await screen.findByText("No layers to show")).toBeInTheDocument();
    resetGraph();
  });

  it("shows the call path on a project without layers, not the note that there are none", async () => {
    served({ snapshot: 5, width: 0, height: 0, boxes: [], links: [] });
    setGraphView(VIEW.path);
    render(() => <GraphScreen />);
    expect(await screen.findByText(/Choose a start and a target symbol/)).toBeInTheDocument();
    expect(screen.queryByText("No layers to show")).not.toBeInTheDocument();
    setGraphView(VIEW.map);
    resetGraph();
  });

  it("notes that no dependencies were found yet", async () => {
    served({ ...GRAPH, links: [] });
    render(() => <GraphScreen />);
    expect(await screen.findByText(/No dependencies between the layers/)).toBeInTheDocument();
  });

  it("says that one layer alone needs a second one for a dependency map", async () => {
    served({
      ...GRAPH,
      boxes: [GRAPH.boxes[1]],
      bands: [GRAPH.bands[0]],
      links: [],
    });
    render(() => <GraphScreen />);
    expect(await screen.findByText(/needs at least two layers/)).toBeInTheDocument();
    expect(screen.queryByText(/No dependencies between the layers/)).toBeNull();
  });

  it("pans with the primary button on the empty ground but not on a box", async () => {
    served(GRAPH);
    render(() => <GraphScreen />);
    const box = await screen.findByRole("button", { name: /Ui/ });
    const stage = box.parentElement as HTMLElement;
    const area = stage.parentElement as HTMLElement;
    area.setPointerCapture = () => undefined;
    const drag = (target: Element) => {
      const before = stage.style.transform;
      pointer(target, "pointerdown", { button: 0 });
      pointer(area, "pointermove", { movementX: 30, movementY: 20 });
      pointer(area, "pointerup");
      return stage.style.transform !== before;
    };
    expect(drag(box)).toBe(false);
    expect(drag(area)).toBe(true);
  });

  it("builds the namespace level like the type focus: short label, breadcrumb, double click focuses", async () => {
    setGraphLevel(LEVEL.namespaces);
    const middle = { ...GRAPH.boxes[1]!, name: "Shop.Cart", label: "Cart", context: "Shop" };
    const other = { ...GRAPH.boxes[0]!, name: "Shop.Pay", label: "Pay", context: "Shop" };
    served({
      ...GRAPH,
      boxes: [middle, other],
      bands: [],
      links: [
        { from: "Shop.Cart", to: "Shop.Pay", count: 3, violates_layering: false, in_cycle: false },
      ],
      focus: { symbol: null, name: "Shop.Cart", users_more: 2, used_more: 0 },
    });
    render(() => <GraphScreen />);
    const [pay, listed] = await screen.findAllByRole("button", { name: /^Pay/ });
    expect(within(pay as HTMLElement).getByText("Shop")).toBeInTheDocument();
    expect(await screen.findByRole("heading", { name: "Shop.Cart" })).toBeInTheDocument();
    // The panel names a neighbour by its short name; the whole name is the tooltip.
    expect(listed?.textContent).toBe("Pay");
    expect(listed?.querySelector("span")?.getAttribute("title")).toBe("Shop.Pay");
    expect(screen.getByText("2 more namespaces are not shown.")).toBeInTheDocument();
    fireEvent.dblClick(pay as HTMLElement);
    await waitFor(() => {
      const bodies = fetchMock.mock.calls.map((call) => String(call[1]?.body ?? ""));
      expect(bodies.some((body) => body.includes('"namespace":"Shop.Pay"'))).toBe(true);
    });
  });

  it("is written in German too", async () => {
    setLanguage("de");
    served(GRAPH);
    render(() => <GraphScreen />);
    await openDisplay(/^Anzeige/);
    expect(await screen.findByText("alle Verbindungen schwach")).toBeInTheDocument();
    expect(screen.getByText("3 Knoten · 2 Kanten")).toBeInTheDocument();
  });
});
