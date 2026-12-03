import { describe, expect, it } from "vitest";
import { ANSWER, HANDLER, VIEW } from "../../tests/usages";
import { CERTAINTY } from "./consts";
import { byCertainty, certaintyCounts, depthsUpTo, listedHits, splitAt } from "./hits";
import type { Hit } from "./types";

describe("listedHits", () => {
  it("lists only the direct hits", () => {
    expect(listedHits(ANSWER).map((hit) => hit.from.id)).toEqual([11, 12, 13]);
  });

  it("narrows the list to the symbol picked in the graph", () => {
    expect(listedHits(ANSWER, HANDLER.id).map((hit) => hit.from.id)).toEqual([12]);
    expect(listedHits(ANSWER, VIEW.id).length).toBe(1);
  });
});

describe("splitAt", () => {
  it("marks a whole word, not the start of a longer name", () => {
    const parts = splitAt("return new AcceptedOperation(args.Accept);", "Accept");
    expect(parts.before).toBe("return new AcceptedOperation(args.");
    expect(parts.after).toBe(");");
  });

  it("marks nothing if the word is only part of other names", () => {
    expect(splitAt("AcceptedOperation", "Accept").word).toBe("");
  });
});

describe("depthsUpTo", () => {
  it("offers every depth and `all` when nothing limits the walk", () => {
    expect(depthsUpTo(null)).toEqual([1, 2, 3, 0]);
  });

  it("offers only the steps up to the limit and never `all`", () => {
    expect(depthsUpTo(1)).toEqual([1]);
    expect(depthsUpTo(2)).toEqual([1, 2]);
  });
});

describe("the certainty filter", () => {
  const hits = listedHits(ANSWER);
  const verified = (hit: Hit): Hit => ({ ...hit, verified: true });
  const mixed = hits.map((hit, index) => (index === 0 ? verified(hit) : hit));

  it("counts the verified hits and the others apart", () => {
    expect(certaintyCounts(mixed)).toEqual({ all: 3, verified: 1, unverified: 2 });
  });

  it("keeps every hit for `all`", () => {
    expect(byCertainty(mixed, CERTAINTY.all)).toEqual(mixed);
  });

  it("keeps only the verified hits, or only the others", () => {
    expect(byCertainty(mixed, CERTAINTY.verified)).toEqual(mixed.slice(0, 1));
    expect(byCertainty(mixed, CERTAINTY.unverified)).toEqual(mixed.slice(1));
  });
});
