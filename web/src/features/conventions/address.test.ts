import { describe, expect, it } from "vitest";
import { readConventionsAddress, writeConventionsAddress } from "./address";
import { RULE_ALL, TAB } from "./consts";

describe("address of the screen Conventions (ADR 0157)", () => {
  it("reads the defaults from an empty query", () => {
    expect(readConventionsAddress(new URLSearchParams())).toEqual({
      tab: TAB.check,
      filter: { text: "", rule: RULE_ALL },
      sort: null,
      rulesSort: null,
    });
  });

  it("writes what differs from the default and reads it back", () => {
    window.history.replaceState(null, "", "/conventions");
    const now = {
      tab: TAB.rules,
      filter: { text: "money", rule: "CHK-101" },
      sort: { column: "rule", direction: "ascending" },
      rulesSort: { column: "on", direction: "descending" },
    } as const;
    writeConventionsAddress(now);
    expect(readConventionsAddress()).toEqual(now);
  });
});
