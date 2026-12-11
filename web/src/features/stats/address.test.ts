import { describe, expect, it } from "vitest";
import { readStatsAddress, writeStatsAddress } from "./address";
import {
  CC_MIN_DEFAULT,
  CC_WINDOW_DEFAULT,
  HOT_VIEW,
  HOT_WINDOW_DEFAULT,
  KINDS_ALL,
  ORDER_CERTAIN,
  TAB,
} from "./consts";

describe("address of the screen Statistics (ADR 0157)", () => {
  it("reads the defaults from an empty query", () => {
    const address = readStatsAddress(new URLSearchParams());
    expect(address).toEqual({
      tab: TAB.overview,
      tests: false,
      kinds: KINDS_ALL,
      language: null,
      order: ORDER_CERTAIN,
      assessment: null,
      hideLeftOut: true,
      sort: null,
      hotWindow: HOT_WINDOW_DEFAULT,
      hotView: HOT_VIEW.map,
      ccWindow: CC_WINDOW_DEFAULT,
      ccMin: CC_MIN_DEFAULT,
      ccHidden: false,
    });
  });

  it("writes what differs from the default and reads it back", () => {
    window.history.replaceState(null, "", "/stats");
    const now = {
      tab: TAB.unused,
      tests: true,
      kinds: "types",
      language: "csharp",
      order: "all",
      assessment: "private",
      hideLeftOut: false,
      sort: { column: "name", direction: "descending" },
      hotWindow: 100,
      hotView: HOT_VIEW.table,
      ccWindow: 300,
      ccMin: 10,
      ccHidden: true,
    } as const;
    writeStatsAddress(now);
    expect(readStatsAddress()).toEqual(now);
  });

  it("drops what it does not know", () => {
    const address = readStatsAddress(
      new URLSearchParams("tab=x&kinds=y&order=z&filter=w&sort=a.up"),
    );
    expect(address.tab).toBe(TAB.overview);
    expect(address.kinds).toBe(KINDS_ALL);
    expect(address.sort).toBeNull();
    expect(readStatsAddress(new URLSearchParams("window=7&view=x"))).toMatchObject({
      hotWindow: HOT_WINDOW_DEFAULT,
      hotView: HOT_VIEW.map,
    });
    expect(readStatsAddress(new URLSearchParams("cc_window=7&cc_min=2"))).toMatchObject({
      ccWindow: CC_WINDOW_DEFAULT,
      ccMin: CC_MIN_DEFAULT,
    });
  });
});
