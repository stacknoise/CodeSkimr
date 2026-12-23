import { describe, expect, it } from "vitest";
import { ticketLink } from "./ticketLink";

const TEMPLATE = "https://tracker.example/browse/{id}";

describe("the address of a ticket", () => {
  it("puts the number into the template and leaves out the mark of #412", () => {
    expect(ticketLink(TEMPLATE, "SHOP-377")).toBe("https://tracker.example/browse/SHOP-377");
    expect(ticketLink(TEMPLATE, "#412")).toBe("https://tracker.example/browse/412");
  });

  it("makes none without a template, or from a number that cannot be one", () => {
    expect(ticketLink("", "SHOP-1")).toBeNull();
    expect(ticketLink(TEMPLATE, "#")).toBeNull();
    expect(ticketLink(TEMPLATE, "..")).toBeNull();
    expect(ticketLink(TEMPLATE, ".")).toBeNull();
  });

  it("encodes what could change the path, the query or the part after it", () => {
    expect(ticketLink(TEMPLATE, "a/../b?x=1#y")).toBe(
      "https://tracker.example/browse/a%2F..%2Fb%3Fx%3D1%23y",
    );
    expect(ticketLink("https://t.example/?q={id}", "A B&c=d")).toBe(
      "https://t.example/?q=A%20B%26c%3Dd",
    );
  });

  it("refuses an address with another scheme or one that is not an address", () => {
    expect(ticketLink("javascript:alert(1)//{id}", "X-1")).toBeNull();
    expect(ticketLink("ftp://t.example/{id}", "X-1")).toBeNull();
    expect(ticketLink("not an address {id}", "X-1")).toBeNull();
  });
});
