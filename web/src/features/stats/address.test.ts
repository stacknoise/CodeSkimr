import { describe, expect, it } from "vitest";
import { codeMapHref, readStatsAddress, writeStatsAddress } from "./address";
import {
  CC_MIN_DEFAULT,
  CC_WINDOW_DEFAULT,
  HOT_VIEW,
  HOT_WINDOW_DEFAULT,
  KINDS_ALL,
  MAP_ROOT,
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
      folder: MAP_ROOT,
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
      folder: "",
    } as const;
    writeStatsAddress(now);
    expect(readStatsAddress()).toEqual(now);
  });

  it("keeps the folder of the code map in the address, only while the map is shown", () => {
    window.history.replaceState(null, "", "/stats");
    const base = readStatsAddress(new URLSearchParams());
    writeStatsAddress({ ...base, tab: TAB.codeMap, folder: "crates/domain" });
    expect(window.location.search).toContain("folder=crates%2Fdomain");
    expect(readStatsAddress().folder).toBe("crates/domain");
    writeStatsAddress({ ...base, tab: TAB.overview, folder: "crates/domain" });
    expect(window.location.search).not.toContain("folder");
  });

  it("gives every folder of the breadcrumb an address of its own", () => {
    window.history.replaceState(null, "", "/stats?tests=1");
    expect(codeMapHref("crates/domain")).toBe("/stats?tests=1&tab=code_map&folder=crates%2Fdomain");
    expect(codeMapHref(MAP_ROOT)).toBe("/stats?tests=1&tab=code_map");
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
