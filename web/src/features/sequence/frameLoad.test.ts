import { beforeEach, describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { loadFrames } from "./frameLoad";
import type { SequenceAnswer } from "./types";

const at = (id: number) => ({ id, qualified_name: `A.F${id}`, kind: "method", layer: null });

const SEQUENCE = {
  snapshot: 1,
  start: at(5),
  depth: 3,
  participants: [],
  calls: [{ caller: at(5) }, { caller: at(6) }],
  cut: 0,
} as unknown as SequenceAnswer;

const FLOW = {
  flow: {
    nodes: [
      { kind: "start", first_line: null, last_line: null },
      { kind: "loop", first_line: 2, last_line: 2 },
      { kind: "step", first_line: 3, last_line: 3 },
      { kind: "end", first_line: null, last_line: null },
    ],
    edges: [
      { from: 0, to: 1, kind: "next" },
      { from: 1, to: 2, kind: "yes" },
      { from: 2, to: 1, kind: "back" },
      { from: 1, to: 3, kind: "no" },
    ],
    max_nodes: 60,
  },
};

useServerSession();

describe("loadFrames", () => {
  beforeEach(() => serve({ "symbols.explain": () => answer(FLOW) }));

  it("reads the flow of every function in the picture once and takes its frames", async () => {
    const frames = await loadFrames(1, SEQUENCE);
    expect([...frames.keys()].sort()).toEqual([5, 6]);
    expect(frames.get(5)).toEqual([{ kind: "loop", first: 2, last: 3 }]);
  });

  it("asks no other function once the right to read source is missing", async () => {
    let asked = 0;
    serve({
      "symbols.explain": () => {
        asked += 1;
        return answer({ code: "AUTH-401" }, 403);
      },
    });
    expect((await loadFrames(1, SEQUENCE)).size).toBe(0);
    expect(asked).toBe(1);
  });

  it("leaves a function without frames when its code cannot be read", async () => {
    serve({ "symbols.explain": () => answer({ code: "XPL-202" }, 400) });
    expect((await loadFrames(1, SEQUENCE)).size).toBe(0);
  });
});
