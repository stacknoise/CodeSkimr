import type { Outline, TypeNode } from "../features/explorer/types";

/** A type of a test outline: the qualified name is `app.<name>`. */
export function typeNode(id: number, name: string, members = 1): TypeNode {
  return { id, name, qualified_name: `app.${name}`, kind: "class", members, language: "rust" };
}

/** An outline with the given types in one namespace of one layer. */
export function outline(...types: TypeNode[]): Outline {
  return {
    snapshot: 1,
    layers: [{ name: "core", namespaces: [{ name: "app", types }] }],
    thresholds: {} as Outline["thresholds"],
  };
}
