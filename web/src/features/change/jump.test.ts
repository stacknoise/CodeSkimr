import { afterEach, describe, expect, it } from "vitest";
import { navigate } from "../../app/router";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { answer, serve, useServerSession } from "../../tests/commands";
import { lineToMark, showInExplorer } from "./jump";

useServerSession();
afterEach(() => {
  requestFocus(null);
  navigate("/");
});

describe("showInExplorer", () => {
  it("takes the line of the usage along, so that the code view marks it", async () => {
    serve({
      "explorer.locate": () => answer({ symbol: { id: 11, kind: "class" } }),
    });
    await showInExplorer(1, "Shop.Checkout.Flow", "class", 5);
    expect(pendingFocus()).toEqual({ type: 11, member: null, kind: null, line: 5 });
  });

  it("asks for no line if the jump has none", async () => {
    serve({
      "explorer.locate": () => answer({ symbol: { id: 11, kind: "class" } }),
    });
    await showInExplorer(1, "Shop.Checkout.Flow", "class");
    expect(pendingFocus()).toEqual({ type: 11, member: null, kind: null });
  });
});

describe("lineToMark", () => {
  it("gives the line of a usage whose holder the change did not touch", () => {
    expect(lineToMark({ line: 12, status: "not_touched" })).toBe(12);
  });

  it("gives no line for a holder that the change adapted, because its code moved", () => {
    expect(lineToMark({ line: 12, status: "adapted" })).toBeUndefined();
  });
});
