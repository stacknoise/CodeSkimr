import { describe, expect, it } from "vitest";
import { readConventionsAddress, writeConventionsAddress } from "./address";
import { RULE_ALL, SEVERITY_ALL, TAB } from "./consts";

describe("address of the screen Conventions (ADR 0157)", () => {
  it("reads the defaults from an empty query", () => {
    expect(readConventionsAddress(new URLSearchParams())).toEqual({
      tab: TAB.check,
      filter: { text: "", rule: RULE_ALL, severity: SEVERITY_ALL, language: null },
      sort: null,
      rulesSort: null,
    });
  });

  it("writes what differs from the default and reads it back", () => {
    window.history.replaceState(null, "", "/conventions");
    const now = {
      tab: TAB.rules,
      filter: { text: "money", rule: "CHK-101", severity: "warning", language: "csharp" },
      sort: { column: "rule", direction: "ascending" },
      rulesSort: { column: "on", direction: "descending" },
    } as const;
    writeConventionsAddress(now);
    expect(readConventionsAddress()).toEqual(now);
  });

  it("falls back to the default for a part it does not know", () => {
    const read = readConventionsAddress(new URLSearchParams("tab=x&sort=broken&rsort=&rule="));
    expect(read.tab).toBe(TAB.check);
    expect(read.sort).toBeNull();
    expect(read.rulesSort).toBeNull();
    expect(read.filter).toEqual({ text: "", rule: "", severity: "", language: null });
  });
});
