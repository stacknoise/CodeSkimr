import { describe, expect, it } from "vitest";
import { place } from "../../sequence/layout";
import { SHOW } from "../../sequence/consts";
import { asSequence, columnOf, ownerOf, shortEnd } from "./model";
import type { PathAnswer, RouteOut } from "./types";

const at = (id: number, name: string) => ({
  id,
  qualified_name: name,
  kind: "method",
  layer: null,
});

const step = (from: [number, string], to: [number, string], confidence = "certain") => ({
  caller: at(...from),
  callee: at(...to),
  path: "a.cs",
  line: 3,
  confidence,
  verified: false,
  alternatives: [],
});

const ROUTE: RouteOut = {
  length: 3,
  confidence: "probable",
  presumed_steps: 1,
  layers: ["Web", "Core"],
  steps: [
    step([1, "Web.Ctl.Run"], [2, "Core.Svc.Do"]),
    step([2, "Core.Svc.Do"], [3, "Core.Repo.Load"], "probable"),
    step([3, "Core.Repo.Load"], [4, "Core.Repo.Read"]),
  ],
};

const ANSWER: PathAnswer = {
  snapshot: 9,
  from: at(1, "Web.Ctl.Run"),
  to: at(4, "Core.Repo.Read"),
  depth: 8,
  routes: [ROUTE],
  cut: false,
};

describe("owner and column", () => {
  it("cuts the owner off a qualified name and splits it into name and namespace", () => {
    expect(ownerOf("Web.Ctl.Run")).toBe("Web.Ctl");
    expect(ownerOf("crate::mod::func")).toBe("crate::mod");
    expect(ownerOf("Alone")).toBe("Alone");
    expect(columnOf("Web.Ctl")).toEqual({ key: "Web.Ctl", name: "Ctl", module: "Web" });
    expect(columnOf("crate::mod")).toEqual({ key: "crate::mod", name: "mod", module: "crate" });
  });
});

describe("asSequence", () => {
  it("makes one column per owner, in the order the path meets them, and one call per step", () => {
    const sequence = asSequence(ROUTE, ANSWER);
    expect(sequence.participants.map((one) => one.name)).toEqual(["Ctl", "Svc", "Repo"]);
    expect(sequence.calls.map((call) => [call.from, call.to])).toEqual([
      [0, 1],
      [1, 2],
      [2, 2],
    ]);
    expect(sequence.calls.map((call) => call.number)).toEqual([1, 2, 3]);
    expect(sequence.start.id).toBe(1);
  });

  it("is drawn by the layout of the sequence view with the presumed step dashed", () => {
    const placed = place(asSequence(ROUTE, ANSWER), SHOW.all);
    expect(placed.calls.map((one) => one.presumed)).toEqual([false, true, false]);
    expect(placed.participants.length).toBe(3);
    expect(placed.calls[2]?.self).toBe(true);
  });
});

describe("shortEnd", () => {
  it("keeps the owner and the name and drops the namespace in front", () => {
    expect(shortEnd("custom_components.task_wheel.domain.dates.week_start")).toBe(
      "dates.week_start",
    );
    expect(shortEnd("crate::mod::func")).toBe("mod.func");
    expect(shortEnd("Alone")).toBe("Alone");
  });
});
