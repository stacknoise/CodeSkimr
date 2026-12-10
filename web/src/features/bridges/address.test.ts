import { describe, expect, it } from "vitest";
import { readBridgesTab, writeBridgesTab } from "./address";
import { TAB } from "./consts";

describe("address of the screen Bridges (ADR 0157)", () => {
  it("reads the first tab from an empty query or an unknown one", () => {
    expect(readBridgesTab(new URLSearchParams())).toBe(TAB.rules);
    expect(readBridgesTab(new URLSearchParams("tab=x"))).toBe(TAB.rules);
  });

  it("writes the second tab, reads it back and leaves the first one out", () => {
    window.history.replaceState(null, "", "/bridges");
    writeBridgesTab(TAB.links);
    expect(readBridgesTab()).toBe(TAB.links);
    writeBridgesTab(TAB.rules);
    expect(window.location.search).toBe("");
  });
});
