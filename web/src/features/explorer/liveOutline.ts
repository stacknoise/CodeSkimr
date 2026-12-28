import { diffMarks, type Mark } from "../../shared/live/changes";
import { MARK } from "../../shared/live/consts";
import type { NamespaceNode, Outline, TypeNode } from "./types";
import { NAME_CHAR } from "./consts";

/** A type of the tree and where it stands, so that a removed one can be put back in its place. */
interface Entry {
  layer: string;
  space: string;
  node: TypeNode;
}

function entriesOf(outline: Outline): Entry[] {
  return outline.layers.flatMap((layer) =>
    layer.namespaces.flatMap((space) =>
      [...space.types, ...(space.module ? [space.module] : []), ...(space.holders ?? [])]
        .filter((node) => node.removed !== true)
        .map((node) => ({ layer: layer.name, space: space.name, node })),
    ),
  );
}

/** How many types the tree holds, the size that a share of marks is measured against. */
export function typeCount(outline: Outline): number {
  return entriesOf(outline).length;
}

/** What the scan did to the types of the tree: new, changed (kind or number of members) and
 * removed ones, by qualified name, which stays the same from scan to scan. */
export function outlineMarks(before: Outline, after: Outline): Map<string, Mark> {
  return diffMarks(
    entriesOf(before),
    entriesOf(after),
    (entry) => entry.node.qualified_name,
    (a, b) => a.node.kind === b.node.kind && a.node.members === b.node.members,
  );
}

function spaceOf(outline: Outline, entry: Entry): NamespaceNode | undefined {
  return outline.layers
    .find((layer) => layer.name === entry.layer)
    ?.namespaces.find((space) => space.name === entry.space);
}

/** `after` with the types that the scan removed put back, marked `removed`, in the namespace they
 * were in. A type whose namespace is gone too is not shown: only what still has a place can stay
 * where it was. Nothing moves: the rows below keep their rows. */
export function withRemoved(
  before: Outline,
  after: Outline,
  marks: ReadonlyMap<string, Mark>,
): Outline {
  const layers = after.layers.map((layer) => ({
    ...layer,
    namespaces: layer.namespaces.map((space) => ({ ...space, types: [...space.types] })),
  }));
  const next: Outline = { ...after, layers };
  let ghost = 0;
  for (const entry of entriesOf(before)) {
    if (marks.get(entry.node.qualified_name) === MARK.removed) {
      // A row is named by the id of its type; the id of a removed type may belong to another type
      // of the new scan now, so a removed one gets an id that no symbol has.
      ghost -= 1;
      spaceOf(next, entry)?.types.push({ ...entry.node, id: ghost, removed: true });
    }
  }
  return next;
}

/** `after` with the removed types that `before` still shows kept as they are. A second read of the
 * same scan (stage 2 ends after the scan) finds nothing removed in the tree itself: what the first
 * read left in its place stays until the screen is left. */
export function keepRemoved(before: Outline, after: Outline): Outline {
  const layers = after.layers.map((layer) => ({
    ...layer,
    namespaces: layer.namespaces.map((space) => ({ ...space, types: [...space.types] })),
  }));
  const next: Outline = { ...after, layers };
  for (const layer of before.layers) {
    for (const space of layer.namespaces) {
      const target = layers
        .find((other) => other.name === layer.name)
        ?.namespaces.find((other) => other.name === space.name);
      target?.types.push(...space.types.filter((node) => node.removed === true));
    }
  }
  return next;
}

/** `outline` without the types that stayed only as removed ones. */
export function withoutRemoved(outline: Outline): Outline {
  return {
    ...outline,
    layers: outline.layers.map((layer) => ({
      ...layer,
      namespaces: layer.namespaces.map((space) => ({
        ...space,
        types: space.types.filter((node) => node.removed !== true),
      })),
    })),
  };
}

/** Whether the qualified name `key` is `name` or lies below it: `Demo` holds `Demo.X`, not `Demo2.X`. */
export function isBelow(key: string, name: string): boolean {
  return key === name || (key.startsWith(name) && !NAME_CHAR.test(key.charAt(name.length)));
}
