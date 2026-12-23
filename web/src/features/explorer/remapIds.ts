import { KEY_SEPARATOR, ROW } from "./consts";
import { groupKey, typeKey } from "./tree";
import type { MemberRow, Outline, SymbolInfo, TypeNode } from "./types";

function typesOf(outline: Outline): TypeNode[] {
  return outline.layers.flatMap((layer) =>
    layer.namespaces.flatMap((space) => [
      ...space.types,
      ...(space.module ? [space.module] : []),
      ...(space.holders ?? []),
    ]),
  );
}

/** The new id of every type whose id changed between two readings of the tree. An edited file gets
 * new symbol ids (ADR 0086), so after a scan a held id may name nothing; the qualified name is what
 * stays. A type that is gone has no entry. */
export function renamedTypes(before: Outline, after: Outline): Map<number, number> {
  const now = new Map(typesOf(after).map((node) => [node.qualified_name, node.id] as const));
  const renamed = new Map<number, number>();
  for (const node of typesOf(before)) {
    const id = now.get(node.qualified_name);
    if (id !== undefined && id !== node.id && node.removed !== true) {
      renamed.set(node.id, id);
    }
  }
  return renamed;
}

/** What names a member from scan to scan: its qualified name and its parameters. */
function memberName(member: MemberRow): string {
  return [member.qualified_name, ...member.parameters].join(KEY_SEPARATOR);
}

/** The id that the member `id` of `before` has in `after`; `null` if there is none. */
export function renamedMember(
  id: number | null,
  before: SymbolInfo | undefined,
  after: SymbolInfo | undefined,
): number | null {
  const was = before?.members.find((member) => member.id === id);
  if (id === null || was === undefined) {
    return id;
  }
  const name = memberName(was);
  return after?.members.find((member) => memberName(member) === name)?.id ?? null;
}

/** The key of a row of a type or a group with the new id of its type; any other key is kept. */
export function renamedKey(key: string, renamed: ReadonlyMap<number, number>): string {
  const [kind, id, group] = key.split(KEY_SEPARATOR);
  const now = renamed.get(Number(id));
  if (now === undefined) {
    return key;
  }
  if (kind === ROW.type) {
    return typeKey(now);
  }
  return kind === ROW.group && group !== undefined ? groupKey(now, group) : key;
}
