import { describe, expect, it } from "vitest";
import { FILTER } from "./consts";
import { filterOffered, offeredChips } from "./offered";
import { parseQuery } from "./parse";
import { markExportPage } from "../../shared/ui/exportPage";

describe("search on an export page", () => {
  it("offers every filter in the app", () => {
    expect(filterOffered(FILTER.constants)).toBe(true);
    expect(parseQuery("k: Route", FILTER.all).filter).toBe(FILTER.constants);
  });

  it("offers only all, types and members, and takes other prefixes as text", () => {
    markExportPage();
    expect(offeredChips().map((chip) => chip.filter)).toEqual([
      FILTER.all,
      FILTER.types,
      FILTER.members,
    ]);
    expect(parseQuery("k: Route", FILTER.all)).toEqual({ filter: FILTER.all, text: "k: Route" });
    expect(parseQuery("t: Money", FILTER.all).filter).toBe(FILTER.types);
  });
});
