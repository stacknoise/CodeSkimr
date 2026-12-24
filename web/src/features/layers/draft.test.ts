import { describe, expect, it } from "vitest";
import {
  addLayer,
  addToLayer,
  covers,
  holderOf,
  isValid,
  levelChoice,
  levelOfChoice,
  levelRows,
  moveLayer,
  ownerOf,
  removeLayer,
  removeNamespace,
  renameLayer,
  rowChoices,
  sameLayers,
  setLevel,
} from "./draft";

const LAYERS = [
  { name: "app", namespaces: ["crates::app"] },
  { name: "domain", namespaces: ["crates::domain"] },
];

describe("covers and ownerOf", () => {
  it("lets a prefix own itself and what lies below it up to a separator", () => {
    expect(covers("crates::app", "crates::app")).toBe(true);
    expect(covers("crates::app", "crates::app::ui")).toBe(true);
    expect(covers("App.Domain", "App.Domain.Order")).toBe(true);
    expect(covers("App.Domain", "App.DomainX")).toBe(false);
  });

  it("names the first layer that owns a name", () => {
    expect(ownerOf(LAYERS, "crates::domain::model")).toBe("domain");
    expect(ownerOf(LAYERS, "crates::cli")).toBeNull();
    const both = [{ name: "all", namespaces: ["crates"] }, ...LAYERS];
    expect(ownerOf(both, "crates::app")).toBe("all");
  });
});

describe("changing the layers", () => {
  it("makes a layer from a choice, trims its name and leaves the prefixes of others locked", () => {
    const next = addLayer(LAYERS, "  cli ", ["crates::cli", "crates::app"]);
    expect(next[2]).toEqual({ name: "cli", namespaces: ["crates::cli"] });
    expect(next[0]?.namespaces).toEqual(["crates::app"]);
  });

  it("locks a prefix that a layer lists exactly, below and above it stays free", () => {
    expect(holderOf(LAYERS, "crates::app")).toBe("app");
    expect(holderOf(LAYERS, "crates::app::ui")).toBeNull();
    expect(holderOf(LAYERS, "crates")).toBeNull();
    const below = addToLayer(LAYERS, 1, ["crates::app::ui", "crates::app"]);
    expect(below[1]?.namespaces).toEqual(["crates::domain", "crates::app::ui"]);
  });

  it("is not valid when two layers list the very same prefix", () => {
    expect(isValid([LAYERS[0]!, { name: "x", namespaces: ["crates::app"] }])).toBe(false);
    expect(isValid([LAYERS[0]!, { name: "x", namespaces: ["crates::app::ui"] }])).toBe(true);
  });

  it("does not add a prefix twice and drops what a wider prefix covers", () => {
    const wide = addToLayer(LAYERS, 1, ["crates"]);
    expect(wide[1]?.namespaces).toEqual(["crates"]);
    const again = addToLayer(wide, 1, ["crates::domain"]);
    expect(again[1]?.namespaces).toEqual(["crates"]);
  });

  it("renames, moves and removes", () => {
    expect(renameLayer(LAYERS, 0, "ui")[0]?.name).toBe("ui");
    expect(moveLayer(LAYERS, 0, 1).map((layer) => layer.name)).toEqual(["domain", "app"]);
    expect(moveLayer(LAYERS, 0, -1)).toEqual(LAYERS);
    expect(moveLayer(LAYERS, 1, 1)).toEqual(LAYERS);
    expect(removeLayer(LAYERS, 0).map((layer) => layer.name)).toEqual(["domain"]);
    expect(removeNamespace(LAYERS, 0, "crates::app")[0]?.namespaces).toEqual([]);
  });
});

describe("isValid and sameLayers", () => {
  it("wants a unique, filled name and a namespace for every layer", () => {
    expect(isValid(LAYERS)).toBe(true);
    expect(isValid([{ name: " ", namespaces: ["a"] }])).toBe(false);
    expect(isValid([{ name: "a", namespaces: [] }])).toBe(false);
    expect(isValid([LAYERS[0]!, { ...LAYERS[1]!, name: "app" }])).toBe(false);
  });

  it("compares by content and order", () => {
    expect(sameLayers(LAYERS, [...LAYERS])).toBe(true);
    expect(sameLayers(LAYERS, [...LAYERS].reverse())).toBe(false);
  });
});

describe("levels of layers (ADR 0280)", () => {
  const FIVE = ["app", "adapters", "i18n", "domain", "web"].map((name) => ({
    name,
    namespaces: [name],
  }));

  it("groups layers of one level in one row and the side lane apart", () => {
    const layers = setLevel(setLevel(setLevel(FIVE, 2, 2), 4, "side"), 3, 4);
    expect(levelRows(layers)).toEqual({
      rows: [
        { number: 1, names: ["app"] },
        { number: 2, names: ["adapters", "i18n"] },
        { number: 4, names: ["domain"] },
      ],
      side: ["web"],
    });
  });

  it("puts a layer without a level in the row of its place in the list", () => {
    expect(levelRows(FIVE).rows.map((row) => row.number)).toEqual([1, 2, 3, 4, 5]);
  });

  it("turns the value of the dropdown into a level and back", () => {
    expect(levelOfChoice("own")).toBeNull();
    expect(levelOfChoice("side")).toBe("side");
    expect(levelOfChoice("3")).toBe(3);
    expect(levelChoice({ name: "a", namespaces: [], level: null })).toBe("own");
    expect(levelChoice({ name: "a", namespaces: [], level: "side" })).toBe("side");
    expect(levelChoice({ name: "a", namespaces: [], level: 3 })).toBe("3");
  });

  it("offers a row for every layer and the one a layer has", () => {
    expect(rowChoices(setLevel(FIVE, 0, 9))).toEqual([1, 2, 3, 4, 5, 9]);
  });
});
