import { describe, expect, it } from "vitest";
import { CERTAINTY } from "./consts";
import { byCertainty, certaintyCounts, hiddenByFilter } from "./filter";

const PLACES = [{ verified: true }, { verified: false }, { verified: false }];

describe("the certainty filter", () => {
  it("counts the verified places and the others apart", () => {
    expect(certaintyCounts(PLACES)).toEqual({ all: 3, verified: 1, unverified: 2 });
  });

  it("keeps every place for `all`", () => {
    expect(byCertainty(PLACES, CERTAINTY.all)).toEqual(PLACES);
  });

  it("keeps only the verified places, or only the others", () => {
    expect(byCertainty(PLACES, CERTAINTY.verified)).toEqual(PLACES.slice(0, 1));
    expect(byCertainty(PLACES, CERTAINTY.unverified)).toEqual(PLACES.slice(1));
  });

  it("names the filter as the reason only when it hides every place", () => {
    const none = certaintyCounts([{ verified: false }]);
    expect(hiddenByFilter(none, CERTAINTY.verified)).not.toBeNull();
    expect(hiddenByFilter(none, CERTAINTY.all)).toBeNull();
    expect(hiddenByFilter(certaintyCounts([]), CERTAINTY.verified)).toBeNull();
  });

  it("does not blame the filter when places of the chosen certainty exist (another filter hid them)", () => {
    const mixed = certaintyCounts(PLACES);
    expect(hiddenByFilter(mixed, CERTAINTY.verified)).toBeNull();
    expect(hiddenByFilter(mixed, CERTAINTY.unverified)).toBeNull();
  });
});
