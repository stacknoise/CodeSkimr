import { describe, expect, it } from "vitest";
import { clampView, pathOf, shownMarkers, slotsOf, spanOf, ticksOf, xOf, zoomAt } from "./geometry";
import { PLOT } from "./consts";
import type { Marker } from "./types";

const WIDTH = 500;
const POINTS = [
  { at: 100, value: 2 },
  { at: 200, value: null },
  { at: 300, value: 6 },
];

describe("the geometry of the drift charts", () => {
  it("spans the times of all lines and gives a single point one second", () => {
    expect(spanOf([POINTS])).toEqual({ from: 100, to: 300 });
    expect(spanOf([[{ at: 5, value: 1 }]])).toEqual({ from: 5, to: 6 });
  });

  it("breaks the line at a scan without a figure", () => {
    const path = pathOf(
      POINTS,
      (at) => at,
      (value) => value,
    );
    expect(path).toBe("M100.0 2.0 M300.0 6.0");
  });

  it("counts the ticks from 0 over the largest value", () => {
    expect(ticksOf([POINTS])[0]).toBe(0);
    expect(Math.max(...ticksOf([POINTS]))).toBeGreaterThanOrEqual(6);
  });

  it("zooms around the pointer and never past all or the edges", () => {
    const span = { from: 0, to: 100 };
    const zoomed = zoomAt({ zoom: 1, offset: 0 }, -5, 100, WIDTH);
    expect(zoomed.zoom).toBeGreaterThan(1);
    expect(zoomed.offset).toBeLessThanOrEqual(0);
    expect(zoomAt({ zoom: 1, offset: 0 }, 5, 100, WIDTH)).toEqual({ zoom: 1, offset: 0 });
    expect(clampView({ zoom: 2, offset: 999 }, WIDTH).offset).toBe(0);
    expect(xOf(0, span, WIDTH, { zoom: 1, offset: 0 })).toBeLessThan(
      xOf(100, span, WIDTH, { zoom: 1, offset: 0 }),
    );
  });

  it("filters the markers by the choice", () => {
    const markers: Marker[] = [
      { at: 1, kind: "program_version", program_version: "1.1.0" },
      { at: 2, kind: "rules_changed", program_version: null },
    ];
    expect(shownMarkers(markers, "all")).toHaveLength(2);
    expect(shownMarkers(markers, "version")).toEqual([markers[0]]);
    expect(shownMarkers(markers, "rules")).toEqual([markers[1]]);
    expect(shownMarkers(markers, "none")).toEqual([]);
  });

  it("keeps the first and the last point inside the plot with room for a dot", () => {
    const span = { from: 0, to: 100 };
    const view = { zoom: 1, offset: 0 };
    expect(xOf(0, span, WIDTH, view)).toBeGreaterThan(PLOT.left);
    expect(xOf(100, span, WIDTH, view)).toBeLessThanOrEqual(WIDTH - PLOT.right - PLOT.dotRadius);
  });

  it("writes a label that would pass the right edge to the left of its line", () => {
    const right = WIDTH - PLOT.right;
    const [last] = slotsOf([{ x: right - 2, text: "Version 1.1.0-rc.28" }], right);
    expect(last).toEqual({ level: 0, flip: true });
  });

  it("puts touching labels on different levels and drops one with no level left", () => {
    const text = "Regeln geändert";
    const marks = [0, 10, 20].map((x) => ({ x: 100 + x, text }));
    const slots = slotsOf(marks, WIDTH);
    expect(slots.map((slot) => slot?.level)).toEqual([0, 1, undefined]);
  });
});
