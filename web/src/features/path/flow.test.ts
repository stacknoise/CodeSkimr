import { describe, expect, it } from "vitest";
import { setLanguage, t } from "../../shared/i18n/i18n";
import { FLOW, KIND_TEXT } from "./consts";
import { layoutFlow } from "./flow";
import type { RouteOut, StepOut } from "./types";

const at = (id: number, name: string, layer: string | null) => ({
  id,
  qualified_name: name,
  kind: "method",
  layer,
});

const step = (
  caller: ReturnType<typeof at>,
  callee: ReturnType<typeof at>,
  kind: string,
): StepOut => ({
  caller,
  callee,
  path: "a.cs",
  line: 1,
  kind,
  confidence: "certain",
  verified: false,
  alternatives: [],
});

const API = at(1, "Shop.Api.Post", "api");
const APP = at(2, "Shop.App.Place", "app");
const APP_TOTAL = at(3, "Shop.App.Total", "app");
const MONEY = at(4, "Shop.Domain.Money", "domain");
const ROUTE: RouteOut = {
  length: 3,
  confidence: "probable",
  presumed_steps: 1,
  layers: ["api", "app", "domain"],
  steps: [
    step(API, APP, "call"),
    { ...step(APP, APP_TOTAL, "call"), confidence: "probable", alternatives: [MONEY] },
    step(APP_TOTAL, MONEY, "type_use"),
  ],
};

describe("layoutFlow", () => {
  it("makes a lane of each layer in the order the path meets them", () => {
    const flow = layoutFlow(ROUTE);
    expect(flow.lanes.map((lane) => lane.layer)).toEqual(["api", "app", "domain"]);
    expect(flow.nodes.map((node) => node.place.id)).toEqual([1, 2, 3, 4]);
    const [first, second, third, last] = flow.nodes;
    expect(second?.y).toBe(third?.y);
    expect((last?.y ?? 0) > (second?.y ?? 0)).toBe(true);
    expect((second?.x ?? 0) - (first?.x ?? 0)).toBe(FLOW.stepWidth);
  });

  it("draws an arrow per step with its kind and marks the presumed one", () => {
    const flow = layoutFlow(ROUTE);
    expect(flow.edges.map((edge) => [edge.number, edge.kind, edge.presumed])).toEqual([
      [1, "call", false],
      [2, "call", true],
      [3, "type_use", false],
    ]);
    expect(flow.edges[1]?.alternatives).toHaveLength(1);
    expect(flow.nodes.map((node) => node.presumed)).toEqual([false, false, true, false]);
    const edge = flow.edges[0];
    expect(edge?.fromX).toBe((flow.nodes[0]?.x ?? 0) + FLOW.boxWidth);
    expect(edge?.toX).toBe(flow.nodes[1]?.x);
  });

  it("puts symbols without a layer in a lane of their own and draws nothing for no steps", () => {
    const flow = layoutFlow({
      ...ROUTE,
      steps: [step(at(1, "A.b", null), at(2, "A.c", "app"), "call")],
    });
    expect(flow.lanes.map((lane) => lane.layer)).toEqual(["", "app"]);
    expect(layoutFlow({ ...ROUTE, steps: [] }).nodes).toHaveLength(0);
  });
});

describe("the room of the flow diagram", () => {
  it("leaves the word of every arrow room between two boxes, in both languages", () => {
    const room = FLOW.stepWidth - FLOW.boxWidth - FLOW.labelPad * 2;
    for (const language of ["en", "de"] as const) {
      setLanguage(language);
      for (const key of Object.values(KIND_TEXT)) {
        expect(t(key).length * FLOW.labelChar, `${language} ${key}`).toBeLessThanOrEqual(room);
      }
    }
    setLanguage("en");
  });

  it("keeps the faint box of the other symbols inside its lane", () => {
    const below = (FLOW.laneHeight - FLOW.boxHeight) / 2 + FLOW.boxHeight;
    expect(below + FLOW.ghostGap + FLOW.ghostHeight).toBeLessThanOrEqual(FLOW.laneHeight);
  });
});
