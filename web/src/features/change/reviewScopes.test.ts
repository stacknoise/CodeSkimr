import { describe, expect, it } from "vitest";
import { scopeChoices } from "./reviewScopes";
import type { ReviewAnswer } from "./reviewTypes";
import { review } from "../../tests/reviewFixtures";
import type { ReleaseEntry } from "../scan/types";

const PICKED = { base: 3, target: 9 };
const RELEASE = { snapshot: 5, name: "v2.3.0" } as ReleaseEntry;

/** A review that looked at the snapshots `targets`, last worked on at `updated`. */
function reviewOf(name: string, targets: number[], updated: number): ReviewAnswer {
  return { ...(review([]) as ReviewAnswer), name, targets, updated };
}

describe("the ways to start a review", () => {
  it("offers the release, the last review and the own choice, in this order", () => {
    const choices = scopeChoices({
      releases: [RELEASE],
      reviews: [reviewOf("old", [4], 10), reviewOf("recent", [7], 20)],
      newest: 9,
      picked: PICKED,
    });
    expect(choices.map((each) => each.id)).toEqual(["release", "last", "own"]);
    expect(choices[0]?.selection).toEqual({ base: 5, target: null });
    expect(choices[1]).toMatchObject({ subject: "recent", selection: { base: 7, target: null } });
    expect(choices[2]?.selection).toEqual(PICKED);
  });

  it("leaves out what has nothing new: a release or a review at the newest snapshot", () => {
    const choices = scopeChoices({
      releases: [{ ...RELEASE, snapshot: 9 }],
      reviews: [reviewOf("recent", [9], 20)],
      newest: 9,
      picked: PICKED,
    });
    expect(choices.map((each) => each.id)).toEqual(["own"]);
  });

  it("offers only the own choice without releases and reviews", () => {
    const choices = scopeChoices({ releases: [], reviews: [], newest: null, picked: PICKED });
    expect(choices.map((each) => each.id)).toEqual(["own"]);
  });
});
