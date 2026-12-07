import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../../shared/project/active";
import { answer, fetchMock, serve, useServerSession } from "../../../tests/commands";
import { PROJECT_ROW } from "../../../tests/project-row";
import { resetLayers } from "../layers";
import { LayersScreen } from "../LayersScreen";
import { clearPicture } from "./picture";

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
  boxes: [],
  bands: [],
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

beforeEach(() => {
  resetLayers();
  clearPicture();
  openProject(1);
  window.history.replaceState(null, "", "/layers?view=picture");
  serve({
    "layers.get": () => answer(LAYERS),
    "projects.list": () => answer([PROJECT_ROW]),
    "graph.modules": () => answer(MODULES),
    "rules.show": () => answer(RULES),
  });
});

afterEach(() => window.history.replaceState(null, "", "/"));

describe("the picture of the layers", () => {
  it("draws the bands, the arrow with its number and the column without a layer", async () => {
    render(() => <LayersScreen />);
    const svg = await screen.findByRole("img", { name: /stacked bands/ }).catch(() => null);
    const picture = svg ?? (await screen.findByLabelText(/stacked bands/));
    expect(within(picture as unknown as HTMLElement).getByLabelText("Layer Api")).toBeTruthy();
    expect(screen.getByLabelText("Layer Data")).toBeTruthy();
    expect(screen.getByLabelText("Modules without a layer")).toBeTruthy();
    expect(screen.getByLabelText("Violation, Data to Api: 4 references")).toBeTruthy();
  });

  it("shows the places of a violation in the side panel when its arrow is pressed", async () => {
    render(() => <LayersScreen />);
    fireEvent.click(await screen.findByLabelText("Violation, Data to Api: 4 references"));
    const panel = await screen.findByRole("complementary", { name: "Details of the picture" });
    expect(within(panel).getByText("Data may not use Api")).toBeInTheDocument();
    expect(within(panel).getByText("Shop.Db.Repo")).toBeInTheDocument();
    fireEvent.click(screen.getByLabelText("Violation, Data to Api: 4 references"));
    await waitFor(() => expect(within(panel).queryByText("Data may not use Api")).toBeNull());
  });

  it("keeps only the violations when asked", async () => {
    window.history.replaceState(null, "", "/layers?view=picture");
    render(() => <LayersScreen />);
    await screen.findByLabelText("Layer Api");
    fireEvent.change(screen.getByLabelText("Show"), { target: { value: "violations" } });
    expect(screen.getByLabelText("Violation, Data to Api: 4 references")).toBeTruthy();
  });

  it("greys the picture out for a project without a scan", async () => {
    serve({
      "layers.get": () => answer({ ...LAYERS, scanned: true, layers: [] }),
      "projects.list": () => answer([PROJECT_ROW]),
    });
    render(() => <LayersScreen />);
    const tab = await screen.findByRole("button", { name: "Picture" });
    await waitFor(() => expect(tab).toBeDisabled());
    expect(tab).toHaveAttribute("title", "A picture needs layers. Set them in the list first.");
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("graph.modules"))).toBe(
      false,
    );
  });

  it("marks a break that only the dependency map sees as presumed", async () => {
    serve({
      "layers.get": () => answer(LAYERS),
      "projects.list": () => answer([PROJECT_ROW]),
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
    render(() => <LayersScreen />);
    fireEvent.click(await screen.findByLabelText("Violation, Data to Api: 4 references"));
    const panel = await screen.findByRole("complementary", { name: "Details of the picture" });
    expect(within(panel).getByText("Presumed")).toBeInTheDocument();
    expect(within(panel).queryByText("Checked")).toBeNull();
  });

  it("goes back to the list with the back button", async () => {
    window.history.replaceState(null, "", "/layers");
    render(() => <LayersScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Picture" }));
    await screen.findByLabelText("Layer Api");
    window.history.back();
    await waitFor(() => expect(screen.queryByLabelText("Layer Api")).toBeNull());
  });
});
