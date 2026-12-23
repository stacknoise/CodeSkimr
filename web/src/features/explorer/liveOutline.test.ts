import { describe, expect, it } from "vitest";
import { isBelow, outlineMarks, withoutRemoved, withRemoved } from "./liveOutline";
import { outline, typeNode } from "../../tests/outline";
import type { Outline, TypeNode } from "./types";

const type = (name: string, members = 1): TypeNode => typeNode(1, name, members);

describe("outlineMarks", () => {
  it("marks new, changed and removed types by qualified name", () => {
    const before = outline(type("A"), type("B", 2), type("C"));
    const after = outline(type("A"), type("B", 5), type("D"));
    expect([...outlineMarks(before, after)]).toEqual([
      ["app.B", "changed"],
      ["app.D", "new"],
      ["app.C", "removed"],
    ]);
  });
});

describe("withRemoved", () => {
  it("puts a removed type back in its namespace, marked, and takes it out again", () => {
    const before = outline(type("A"), type("C"));
    const after = outline(type("A"));
    const marks = outlineMarks(before, after);
    const shown = withRemoved(before, after, marks);
    expect(shown.layers[0]?.namespaces[0]?.types.map((node) => [node.name, node.removed])).toEqual([
      ["A", undefined],
      ["C", true],
    ]);
    expect(withoutRemoved(shown).layers[0]?.namespaces[0]?.types.map((n) => n.name)).toEqual(["A"]);
  });

  it("leaves a type out whose namespace is gone", () => {
    const before = outline(type("A"));
    const after: Outline = { ...before, layers: [{ name: "core", namespaces: [] }] };
    const marks = outlineMarks(before, after);
    expect(withRemoved(before, after, marks).layers[0]?.namespaces).toEqual([]);
  });
});

describe("isBelow", () => {
  it("holds the names below a name and not those that only start like it", () => {
    expect(isBelow("Demo.X", "Demo")).toBe(true);
    expect(isBelow("Demo", "Demo")).toBe(true);
    expect(isBelow("Demo2.X", "Demo")).toBe(false);
  });
});
