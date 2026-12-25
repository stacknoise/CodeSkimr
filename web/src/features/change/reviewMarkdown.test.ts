import { describe, expect, it } from "vitest";
import { levelIndex } from "./reviewRows";
import { reviewMarkdown } from "./reviewMarkdown";
import { ITEM, LEVELS, OTHER, review } from "../../tests/reviewFixtures";
import type { ReviewAnswer } from "./reviewTypes";

/** The review of the fixtures with the given items, typed. */
function answerOf(items: unknown[]): ReviewAnswer {
  return review(items) as ReviewAnswer;
}

describe("the Markdown of a review", () => {
  it("names the review and its progress and lists what is open, the highest level first", () => {
    const answer = answerOf([OTHER, ITEM]);
    const text = reviewMarkdown(answer, levelIndex(LEVELS.levels));
    expect(text).toMatch(/^# Review: /);
    expect(text).toContain("## Still open");
    const lines = text.split("\n").filter((line) => line.startsWith("- "));
    expect(lines).toHaveLength(2);
    expect(lines[0]).toContain("`Shop.Cart.Pay` · High · ");
    expect(lines[1]).toContain("`Shop.Cart.Total` · Routine");
  });

  it("leaves the checked items out and the heading for them when nothing is open", () => {
    const answer = answerOf([{ ...ITEM, state: "checked" }]);
    const text = reviewMarkdown(answer, levelIndex([]));
    expect(text).not.toContain("## Still open");
    expect(text).not.toContain("Shop.Cart.Pay");
  });

  it("names a symbol without a level by its name alone", () => {
    const text = reviewMarkdown(answerOf([ITEM]), levelIndex([]));
    expect(text).toContain("- `Shop.Cart.Pay`");
  });

  it("puts a symbol without a level after routine and keeps one that changed again", () => {
    const again = { ...ITEM, state: "checked", freshness: "content", name: "Shop.Cart.Plain" };
    const text = reviewMarkdown(answerOf([again, OTHER]), levelIndex(LEVELS.levels));
    const lines = text.split("\n").filter((line) => line.startsWith("- "));
    expect(lines[0]).toContain("`Shop.Cart.Total` · Routine");
    expect(lines[1]).toBe("- `Shop.Cart.Plain`");
  });

  it("names the progress", () => {
    expect(reviewMarkdown(answerOf([ITEM]), levelIndex([]))).toContain(
      "0 of 1 checked, 0 put off, 0 changed again.",
    );
  });
});
