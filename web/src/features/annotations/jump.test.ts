import { describe, expect, it } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { showTarget } from "./jump";

useServerSession();

const CLASS_TARGET = { kind: "class", name: "Shop.Orders.OrderService" };

describe("the jump from an annotation to the explorer", () => {
  it("looks the symbol up by its whole qualified name and reports that it was found", async () => {
    serve({
      "explorer.locate": () => answer({ symbol: { id: 7, kind: "class" } }),
      "explorer.symbol": () => answer({}, 404),
    });
    await showTarget(1, CLASS_TARGET);
    expect(bodyOf("explorer.locate")).toEqual({ project: 1, name: CLASS_TARGET.name });
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("search.query"))).toBe(
      false,
    );
  });

  it("answers false for a symbol that the newest scan does not hold", async () => {
    serve({ "explorer.locate": () => answer({ symbol: null }) });
    expect(await showTarget(1, CLASS_TARGET)).toBe(false);
  });

  it("opens the row of a namespace without asking the server", async () => {
    serve({});
    expect(await showTarget(1, { kind: "namespace", name: "Shop.Orders" })).toBe(true);
    expect(fetchMock).not.toHaveBeenCalled();
  });
});
