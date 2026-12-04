import { afterEach, describe, expect, it } from "vitest";
import { navigate } from "../../app/router";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { answer, serve, useServerSession } from "../../tests/commands";
import { openInExplorer } from "./usages";

useServerSession();
afterEach(() => {
  requestFocus(null);
  navigate("/");
});

const PLACE = { id: 11, qualified_name: "A.B.run", kind: "method", layer: null };

function symbolWith(breadcrumb: Array<{ id: number; name: string; kind: string }>) {
  serve({ "explorer.symbol": () => answer({ breadcrumb }) });
}

describe("openInExplorer", () => {
  it("opens a member in the nearest type of its path", async () => {
    symbolWith([
      { id: 1, name: "A", kind: "namespace" },
      { id: 3, name: "Outer", kind: "class" },
      { id: 4, name: "Inner", kind: "class" },
    ]);
    await openInExplorer(1, PLACE);
    expect(pendingFocus()).toEqual({ type: 4, member: 11, kind: "method" });
  });

  it("skips a function that stands between the member and its type", async () => {
    symbolWith([
      { id: 3, name: "Outer", kind: "class" },
      { id: 5, name: "helper", kind: "function" },
    ]);
    await openInExplorer(1, PLACE);
    expect(pendingFocus()).toEqual({ type: 3, member: 11, kind: "method" });
  });

  it("opens a function that has no type in the module that holds it", async () => {
    symbolWith([
      { id: 1, name: "pkg", kind: "namespace" },
      { id: 2, name: "util", kind: "module" },
    ]);
    await openInExplorer(1, { ...PLACE, kind: "function" });
    expect(pendingFocus()).toEqual({ type: 2, member: 11, kind: "function" });
  });

  it("opens a type of a module in the type, not in the module", async () => {
    symbolWith([
      { id: 2, name: "util", kind: "module" },
      { id: 3, name: "Outer", kind: "class" },
    ]);
    await openInExplorer(1, PLACE);
    expect(pendingFocus()).toEqual({ type: 3, member: 11, kind: "method" });
  });

  it("takes the line of the place along", async () => {
    symbolWith([{ id: 3, name: "Outer", kind: "class" }]);
    await openInExplorer(1, { ...PLACE, line: 42 });
    expect(pendingFocus()).toEqual({ type: 3, member: 11, kind: "method", line: 42 });
  });

  it("opens a module as a row of its own", async () => {
    await openInExplorer(1, { ...PLACE, id: 2, kind: "module" });
    expect(pendingFocus()).toEqual({ type: 2, member: null, kind: null });
  });

  it("opens the symbol itself when no type is in its path", async () => {
    symbolWith([{ id: 1, name: "A", kind: "namespace" }]);
    await openInExplorer(1, PLACE);
    expect(pendingFocus()).toEqual({ type: 11, member: null, kind: "method" });
  });
});
