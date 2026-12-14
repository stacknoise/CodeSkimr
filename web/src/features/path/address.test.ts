import { describe, expect, it } from "vitest";
import { readPathAddress, writePathAddress } from "./address";
import { SHOWN } from "./consts";

const NOW = {
  from: { id: 7, name: "Shop.Ctl.Run" },
  to: { id: 9, name: "Shop::Repo::read" },
  depth: 12,
  count: 5,
  tests: true,
  shown: SHOWN.sequence,
};

describe("the address of the page Path", () => {
  it("writes the ends and the limits and reads them back", () => {
    writePathAddress(NOW);
    expect(readPathAddress()).toEqual(NOW);
  });

  it("leaves the defaults out of the address and reads a broken one as the defaults", () => {
    writePathAddress({
      ...NOW,
      from: null,
      to: null,
      depth: 8,
      count: 3,
      tests: false,
      shown: SHOWN.list,
    });
    expect(window.location.search).toBe("");
    const broken = readPathAddress(new URLSearchParams("from=x:y&depth=99&paths=0&shown=what"));
    expect(broken).toMatchObject({ from: null, depth: 8, count: 3, shown: SHOWN.list });
  });
});
