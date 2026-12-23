import { describe, expect, it } from "vitest";
import { MARK } from "../../shared/live/consts";
import { boxKey, graphMarks, linkKey, reuseGraph } from "./liveGraph";
import type { GraphData, LayerBox, LayerLink } from "./types";

const box = (name: string, types: number, x = 0): LayerBox => ({
  name,
  label: name,
  context: "",
  x,
  y: 0,
  width: 10,
  height: 10,
  rank: 0,
  order: 0,
  layer: null,
  types,
  symbol: null,
});
const link = (from: string, to: string, count: number): LayerLink => ({
  from,
  to,
  count,
  violates_layering: false,
  in_cycle: false,
});
const map = (boxes: LayerBox[], links: LayerLink[]): GraphData => ({
  snapshot: 1,
  width: 100,
  height: 100,
  boxes,
  bands: [],
  links,
  focus: null,
  unresolved: [],
});

describe("graphMarks", () => {
  it("marks new and changed boxes and links, not removed ones, and not a box that only moved", () => {
    const before = map([box("a", 1), box("b", 2), box("c", 3)], [link("a", "b", 1)]);
    const after = map(
      [box("a", 1, 50), box("b", 5), box("d", 1)],
      [link("a", "b", 2), link("b", "d", 1)],
    );
    expect(Object.fromEntries(graphMarks(before, after))).toEqual({
      [boxKey("b")]: MARK.changed,
      [boxKey("d")]: MARK.new,
      [linkKey({ from: "a", to: "b" })]: MARK.changed,
      [linkKey({ from: "b", to: "d" })]: MARK.new,
    });
  });
});

describe("reuseGraph", () => {
  it("keeps the old object of a box that did not change", () => {
    const old = box("a", 1);
    const next = reuseGraph(map([old], []), map([box("a", 1), box("b", 1)], []));
    expect(next.boxes[0]).toBe(old);
  });
});
