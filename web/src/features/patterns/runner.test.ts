import { describe, expect, it } from "vitest";
import { KIND } from "./consts";
import { LESSONS } from "./lessons.generated";
import { nothingRuns, runTryout, startingParts } from "./runner";

const observer = LESSONS.find((l) => l.id === "observer");

describe("the try-out of a lesson", () => {
  it("starts with the switches the lesson file sets", () => {
    expect(startingParts(observer!)).toEqual({ mail: true, stock: true, audit: false });
  });

  it("lets every part that is on do its work and names the others as skipped", () => {
    const lines = runTryout(observer!, startingParts(observer!));
    expect(lines.map((line) => line.kind)).toEqual([KIND.ran, KIND.ran, KIND.skipped]);
    expect(lines[0]?.text).toContain("example.test");
  });

  it("does nothing when every part is off", () => {
    const lines = runTryout(observer!, { mail: false, stock: false, audit: false });
    expect(nothingRuns(lines)).toBe(true);
  });
});

describe("the lessons", () => {
  it("have five steps and code in the three languages", () => {
    for (const lesson of LESSONS) {
      expect(lesson.steps).toHaveLength(5);
      expect(Object.keys(lesson.code).sort()).toEqual(["python", "rust", "typescript"]);
    }
  });
});
