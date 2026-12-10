import { describe, expect, it } from "vitest";
import { FRAME } from "./consts";
import type { CallOut } from "./types";
import { placeFrames } from "./frameLayout";
import type { PlacedCall } from "./layout";

const placed = (line: number, y: number): PlacedCall =>
  ({
    call: { caller: { id: 1 }, line, depth: 1 } as unknown as CallOut,
    fromX: 100,
    toX: 300,
    y,
    self: false,
    presumed: false,
  }) satisfies PlacedCall;

describe("placeFrames", () => {
  it("draws a loop around a branch as two frames, the loop outside", () => {
    const calls = [placed(5, 104), placed(6, 152)];
    const frames = new Map([
      [
        1,
        [
          { kind: FRAME.loop, first: 3, last: 8 },
          { kind: FRAME.then, first: 4, last: 7 },
        ],
      ],
    ]);
    const [loop, branch] = placeFrames(calls, [0, 1], frames);
    expect(loop?.kind).toBe(FRAME.loop);
    expect(branch?.kind).toBe(FRAME.then);
    expect(loop!.x).toBeLessThan(branch!.x);
    expect(loop!.y).toBeLessThan(branch!.y);
    expect(loop!.y + loop!.height).toBeGreaterThan(branch!.y + branch!.height);
  });
});
