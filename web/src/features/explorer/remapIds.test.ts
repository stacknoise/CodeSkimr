import { describe, expect, it } from "vitest";
import { renamedKey, renamedMember, renamedTypes } from "./remapIds";
import { groupKey, typeKey } from "./tree";
import type { MemberRow, Outline, SymbolInfo, TypeNode } from "./types";

function node(id: number, name: string): TypeNode {
  return { id, name, qualified_name: `app.${name}`, kind: "class", members: 1, language: "rust" };
}

function outline(...types: TypeNode[]): Outline {
  return {
    snapshot: 1,
    layers: [{ name: "core", namespaces: [{ name: "app", types }] }],
    thresholds: {} as Outline["thresholds"],
  };
}

function member(id: number, name: string): MemberRow {
  return {
    id,
    name,
    qualified_name: `app.A.${name}`,
    kind: "method",
    visibility: null,
    signature: null,
    parameters: [],
    complexity: null,
    complexity_rating: null,
    usages: 0,
    first_line: 1,
    last_line: 2,
  };
}

function info(...members: MemberRow[]): SymbolInfo {
  return { members } as SymbolInfo;
}

describe("renamedTypes", () => {
  it("maps an old id to the new id of the same qualified name, and leaves the rest out", () => {
    const before = outline(node(1, "A"), node(2, "B"), node(3, "C"));
    const after = outline(node(1, "A"), node(20, "B"));
    expect([...renamedTypes(before, after)]).toEqual([[2, 20]]);
  });
});

describe("renamedKey", () => {
  it("renames the keys of a type and of its group, and keeps the others", () => {
    const renamed = new Map([[2, 20]]);
    expect(renamedKey(typeKey(2), renamed)).toBe(typeKey(20));
    expect(renamedKey(groupKey(2, "methods"), renamed)).toBe(groupKey(20, "methods"));
    expect(renamedKey(typeKey(5), renamed)).toBe(typeKey(5));
  });
});

describe("renamedMember", () => {
  it("finds the member by name in the new reading", () => {
    expect(renamedMember(7, info(member(7, "run")), info(member(70, "run")))).toBe(70);
    expect(renamedMember(7, info(member(7, "run")), info(member(71, "other")))).toBeNull();
    expect(renamedMember(null, undefined, undefined)).toBeNull();
  });
});
