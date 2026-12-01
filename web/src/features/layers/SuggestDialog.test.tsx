import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { PROJECT_ROW } from "../../tests/project-row";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { openProject } from "../../shared/project/active";
import { setLanguage } from "../../shared/i18n/i18n";
import { layersDraft, resetLayers } from "./layers";
import { LayersScreen } from "./LayersScreen";
import { closeSuggest } from "./suggest";
import type { LayersData, Suggestion } from "./types";

const FOUND: Suggestion = {
  snapshot: 2,
  editable: true,
  layers: [
    { name: "layer-1", namespaces: ["core", "audit"], may_use: [], back_references: 1 },
    { name: "layer-2", namespaces: ["sales"], may_use: ["layer-1"], back_references: 0 },
  ],
  references: 1240,
  unplaced: ["lonely"],
  followed_parent: [],
  toml: '[[layers]]\nname = "layer-1"\nnamespaces = ["core", "audit"]\nmay_use = []\n',
};
const SAVED = { project: 1, snapshot: 3, files: 1, symbols: 1, references: 0, seconds: 0.1 };

useServerSession();

beforeEach(() => {
  closeSuggest();
  resetLayers();
  openProject(1);
  setLanguage("en");
});

/** A server that answers the suggestion and keeps what `layers.set` was given. */
function server(found: Suggestion) {
  const read: LayersData = {
    editable: true,
    scanned: true,
    layers: [],
    namespaces: [{ name: "core", types: 3, layer: null }],
    file_version: "5",
  };
  fetchMock.mockImplementation((path: string) => {
    const id = path.replace("/api/v1/commands/", "");
    const known: Record<string, unknown> = {
      "layers.get": read,
      "layers.suggest": found,
      "layers.set": { layers: found.layers.length },
      "projects.list": [PROJECT_ROW],
      "projects.rescan": SAVED,
    };
    return Promise.resolve(answer(known[id] ?? { snapshot: 2, layers: [], thresholds: {} }));
  });
}

async function opened() {
  render(() => <LayersScreen />);
  fireEvent.click(await screen.findByRole("button", { name: "Suggest from dependencies …" }));
  await screen.findByRole("dialog", { name: "Suggest layers" });
  await waitFor(() => expect(screen.queryByText("Measuring the dependencies …")).toBeNull());
}

describe("SuggestDialog", () => {
  it("shows the layers, the text for the file and what to check, and stores nothing", async () => {
    server(FOUND);
    await opened();
    expect(await screen.findByText(/From 1,240 checked references/)).toBeInTheDocument();
    expect(screen.getByText("layer-2")).toBeInTheDocument();
    expect(screen.getByText("1 back reference")).toBeInTheDocument();
    expect(screen.getByText("clear")).toBeInTheDocument();
    expect(screen.getByText(/No dependency, so no layer: lonely/)).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("layers.set"))).toBe(false);
  });

  it("takes the layers over into the editor without saving them", async () => {
    server(FOUND);
    await opened();
    fireEvent.click(await screen.findByRole("button", { name: "Take over into the editor" }));
    await waitFor(() => expect(layersDraft()).toHaveLength(2));
    expect(layersDraft()[1]).toMatchObject({ name: "layer-2", may_use: ["layer-1"] });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("layers.set"))).toBe(false);
  });

  it("writes the layers with their may_use and scans again", async () => {
    server(FOUND);
    await opened();
    fireEvent.click(await screen.findByRole("button", { name: "Write into .codeskimr.toml" }));
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("layers.set"))).toBe(true),
    );
    const sent = fetchMock.mock.calls.find(([path]) => String(path).endsWith("layers.set"));
    const body = JSON.parse((sent?.[1] as { body: string }).body) as { layers: unknown[] };
    expect(body.layers[1]).toMatchObject({ name: "layer-2", may_use: ["layer-1"] });
  });

  it("says so when there is nothing to suggest", async () => {
    server({ ...FOUND, layers: [], unplaced: [] });
    await opened();
    expect(await screen.findByText(/no dependencies between namespaces/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Take over into the editor" })).toBeDisabled();
  });

  it("does not offer to write into a Git project", async () => {
    server({ ...FOUND, editable: false });
    await opened();
    expect(
      await screen.findByRole("button", { name: "Write into .codeskimr.toml" }),
    ).toBeDisabled();
  });
});
