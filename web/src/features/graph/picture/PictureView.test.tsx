import { cleanup, fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../../tests/commands";
import { PROJECT_ROW } from "../../../tests/project-row";
import { setLanguage } from "../../../shared/i18n/i18n";
import { LEVEL, VIEW } from "../consts";
import { graphView, resetGraph, setGraphLevel, setGraphView } from "../graph";
import { GraphScreen } from "../GraphScreen";
import { clearPicture, pictureSelected } from "./picture";
import { PICTURE_GROUP_NAME } from "../consts";

const LAYERS = {
  editable: true,
  scanned: true,
  layers: [
    { name: "Api", namespaces: ["Shop.Api"] },
    { name: "Data", namespaces: ["Shop.Db"] },
  ],
  namespaces: [],
  file_version: "1",
};

const row = (name: string, layer: string | null) => ({
  name,
  layer,
  incoming: 1,
  outgoing: 1,
  stability: null,
  types: 3,
  files: 2,
  in_cycle: false,
  violations: 0,
});

const MODULES = {
  snapshot: 1,
  width: 0,
  height: 0,
  boxes: [
    {
      name: "Api",
      label: "Api",
      x: 0,
      y: 0,
      rank: 0,
      layer: "Api",
      width: 160,
      height: 44,
      order: 0,
      types: 5,
      symbol: null,
      context: "",
    },
  ],
  bands: [{ name: "Api", rank: 0, y: 0, height: 60 }],
  links: [{ from: "Shop.Db", to: "Shop.Api", count: 4, violates_layering: true, in_cycle: false }],
  focus: null,
  unresolved: [],
  modules: [row("Shop.Api", "Api"), row("Shop.Db", "Data"), row("Shop.Old", null)],
  modules_more: 0,
  cycles: [],
  violations: [],
  risks: [],
};

const RULES = {
  scanned: true,
  rules: [
    {
      id: "layers",
      kind: "layers",
      from: "",
      to: "",
      internal: [],
      reason: null,
      allowed: [{ layer: "Data", may_use: [] }],
      new: 1,
      violations: [
        {
          from: "Shop.Db.Repo",
          to: "Shop.Api.Dto",
          old: false,
          places: [{ path: "db/repo.rs", line: 4, column: 1 }],
          ring: null,
          from_symbol: { id: 7, kind: "class" },
          to_symbol: null,
          from_layer: "Data",
          to_layer: "Api",
        },
      ],
    },
  ],
};

useServerSession();

const SERVE = {
  "layers.get": () => answer(LAYERS),
  "projects.list": () => answer([PROJECT_ROW]),
  "graph.layers": () => answer(MODULES),
  "graph.modules": () => answer(MODULES),
  "rules.show": () => answer(RULES),
};

beforeEach(() => {
  resetGraph();
  clearPicture();
  setLanguage("en");
  setGraphLevel(LEVEL.layers);
  setGraphView(VIEW.picture);
  openProject(1);
  serve(SERVE);
});

const VIOLATION = "Violation, Data to Api: 4 references";

describe("the picture of the layers on the dependencies page", () => {
  it("gives way to the map when another level is chosen", () => {
    setGraphLevel(LEVEL.modules);
    expect(graphView()).toBe(VIEW.map);
    setGraphLevel(LEVEL.layers);
    setGraphView(VIEW.picture);
    setGraphLevel(LEVEL.layers);
    expect(graphView()).toBe(VIEW.picture);
  });

  it("draws the bands, the arrow with its number and the column without a layer", async () => {
    render(() => <GraphScreen />);
    expect(await screen.findByLabelText("Layer Api")).toBeTruthy();
    expect(screen.getByLabelText("Layer Data")).toBeTruthy();
    expect(screen.getByLabelText("Modules without a layer")).toBeTruthy();
    expect(screen.getByLabelText(VIOLATION)).toBeTruthy();
  });

  it("puts the name of a layer and what it may use into one text", async () => {
    render(() => <GraphScreen />);
    const band = await screen.findByLabelText("Layer Data");
    const heads = band.querySelectorAll("text");
    expect(heads[0]?.querySelector("tspan")?.textContent).toBe("may use nothing");
  });

  it("stops the line of an arrow at the base of its head", async () => {
    render(() => <GraphScreen />);
    const arrow = await screen.findByLabelText(VIOLATION);
    const [hit, stroke] = [...arrow.querySelectorAll("line")];
    const tip = Number(
      arrow.querySelector("polygon")?.getAttribute("points")?.split(" ")[0]?.split(",")[1],
    );
    expect(Math.abs(Number(stroke?.getAttribute("y2")) - tip)).toBeGreaterThan(0);
    expect(hit?.getAttribute("y2")).toBe(stroke?.getAttribute("y2"));
  });

  it("zooms with the wheel like the other diagrams", async () => {
    render(() => <GraphScreen />);
    const svg = await screen.findByLabelText(/stacked bands/);
    const stage = svg.parentElement as HTMLElement;
    const before = stage.style.transform;
    fireEvent.wheel(stage.parentElement as HTMLElement, { deltaY: -100 });
    await waitFor(() => expect(stage.style.transform).not.toBe(before));
  });

  it("shows the legend below the picture", async () => {
    render(() => <GraphScreen />);
    const svg = await screen.findByLabelText(/stacked bands/);
    const legend = screen.getByText("no layer");
    expect(svg.compareDocumentPosition(legend) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("shows the places of a violation in the side panel when its arrow is pressed", async () => {
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByLabelText(VIOLATION));
    const panel = await screen.findByRole("complementary", { name: "Details of the picture" });
    expect(within(panel).getByText("Data may not use Api")).toBeInTheDocument();
    expect(within(panel).getByText("Shop.Db.Repo")).toBeInTheDocument();
    fireEvent.click(screen.getByLabelText(VIOLATION));
    await waitFor(() => expect(within(panel).queryByText("Data may not use Api")).toBeNull());
  });

  it("draws an arrow against the layering red only when selected or when only violations are shown", async () => {
    render(() => <GraphScreen />);
    const arrow = () => screen.getByLabelText(VIOLATION);
    const red = () => String(arrow().getAttribute("class")).includes("violation");
    await screen.findByLabelText(VIOLATION);
    expect(red()).toBe(false);
    fireEvent.click(arrow());
    expect(red()).toBe(true);
    fireEvent.click(arrow());
    expect(red()).toBe(false);
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: "violations" } });
    expect(red()).toBe(true);
  });

  it("keeps only the violations when asked", async () => {
    render(() => <GraphScreen />);
    await screen.findByLabelText("Layer Api");
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: "violations" } });
    expect(screen.getByLabelText(VIOLATION)).toBeTruthy();
  });

  it("says why there is no picture for a project without layers", async () => {
    serve({ ...SERVE, "layers.get": () => answer({ ...LAYERS, layers: [] }) });
    render(() => <GraphScreen />);
    expect(
      await screen.findByText("A picture needs layers. Set them in the list first."),
    ).toBeTruthy();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("graph.modules"))).toBe(
      false,
    );
  });

  it("marks a break that only the dependency map sees as presumed", async () => {
    serve({
      ...SERVE,
      "graph.modules": () =>
        answer({
          ...MODULES,
          violations: [
            {
              edge: { from: "Shop.Db", to: "Shop.Api", count: 4 },
              from_layer: "Data",
              to_layer: "Api",
            },
          ],
        }),
      "rules.show": () => answer({ scanned: true, rules: [] }),
    });
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByLabelText(VIOLATION));
    const panel = await screen.findByRole("complementary", { name: "Details of the picture" });
    expect(within(panel).getByText("Presumed")).toBeInTheDocument();
    expect(within(panel).queryByText("Checked")).toBeNull();
  });

  it("selects the group again when the user comes back (ADR 0157)", async () => {
    window.history.replaceState(null, "", "/graph");
    render(() => <GraphScreen />);
    fireEvent.click(await screen.findByLabelText(VIOLATION));
    await waitFor(() => expect(pictureSelected()).not.toBeNull());
    const chosen = pictureSelected();
    await waitFor(() =>
      expect(window.history.state?.views?.[PICTURE_GROUP_NAME]?.data.id).toBe(chosen),
    );
    expect(window.location.search).toContain("view=picture");

    cleanup();
    resetGraph();
    clearPicture();
    setGraphView(VIEW.map);
    render(() => <GraphScreen />);

    await screen.findByLabelText(VIOLATION);
    await waitFor(() => expect(pictureSelected()).toBe(chosen));
  });
});
