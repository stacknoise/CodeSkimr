import { describe, expect, it } from "vitest";
import { outlineMarks, withoutRemoved, withRemoved } from "./liveOutline";
import type { Outline, TypeNode } from "./types";

function type(name: string, members = 1): TypeNode {
  return { id: 1, name, qualified_name: `app.${name}`, kind: "class", members, language: "rust" };
}

function outline(...types: TypeNode[]): Outline {
  return {
    snapshot: 1,
    layers: [{ name: "core", namespaces: [{ name: "app", types }] }],
    thresholds: {} as Outline["thresholds"],
  };
}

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
