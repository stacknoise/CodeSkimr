import { describe, expect, it } from "vitest";
import { sortOf, sortText } from "../../shared/table/sort";
import { readChangeAddress, writeChangeAddress } from "./address";
import { TAB } from "./consts";
import { NO_FILTER } from "./filter";

describe("address of the screen Change", () => {
  it("reads the defaults from an empty query", () => {
    const address = readChangeAddress(new URLSearchParams());
    expect(address.tab).toBe(TAB.impact);
    expect(address.filter).toEqual(NO_FILTER);
    expect(address.picked).toEqual({ base: null, target: null });
    expect(address.impactSort).toBeNull();
  });

  it("writes what differs from the default and reads it back", () => {
    window.history.replaceState(null, "", "/change");
    writeChangeAddress({
      project: 4,
      tab: TAB.compare,
      filter: { ...NO_FILTER, query: "foo", onlyPublic: true },
      picked: { base: 3, target: 7 },
      impactSort: null,
      compareSort: { column: "name", direction: "descending" },
    });
    expect(window.location.search).toContain("tab=compare");
    expect(window.location.search).not.toContain("cause");
    const back = readChangeAddress();
    expect(back.tab).toBe(TAB.compare);
    expect(back.filter.query).toBe("foo");
    expect(back.filter.onlyPublic).toBe(true);
    expect(back.picked).toEqual({ base: 3, target: 7 });
    expect(back.compareSort).toEqual({ column: "name", direction: "descending" });
  });

  it("keeps the further scans of a target made of several snapshots", () => {
    window.history.replaceState(null, "", "/change");
    writeChangeAddress({
      project: 4,
      tab: TAB.compare,
      filter: NO_FILTER,
      picked: { base: 3, target: 7, more: [4, 5] },
      impactSort: null,
      compareSort: null,
    });
    expect(window.location.search).toContain("more=4%2C5");
    expect(readChangeAddress().picked).toEqual({ base: 3, target: 7, more: [4, 5] });
  });

  it("drops an unknown tab, a bad scan and a bad sort", () => {
    const address = readChangeAddress(new URLSearchParams("tab=x&base=-2&isort=name.up"));
    expect(address.tab).toBe(TAB.impact);
    expect(address.picked.base).toBeNull();
    expect(address.impactSort).toBeNull();
  });

  it("round-trips a sort", () => {
    const sort = { column: "kind", direction: "ascending" } as const;
    expect(sortOf(sortText(sort))).toEqual(sort);
    expect(sortText(null)).toBeNull();
  });
});
