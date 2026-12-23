import { ARROW_ID_SEPARATOR, CHIP, LINK, NAME_SEPARATORS, RULE_KIND } from "./consts";
import { sortedOptions } from "../../../shared/ui/sortedOptions";
import type { ModuleRow } from "../types";
import type { RuleOut } from "../../rules/types";
import type {
  Arrow,
  Band,
  Cell,
  Chip,
  Group,
  LooseLink,
  PictureInput,
  PictureModel,
} from "./types";

/** Whether `name` is `prefix` or lies below it. */
export function isUnder(name: string, prefix: string): boolean {
  const have = name.split(NAME_SEPARATORS);
  const want = prefix.split(NAME_SEPARATORS);
  return want.length <= have.length && want.every((part, at) => part === have[at]);
}

/** The layer that holds a prefix of a rule: a module under it, or a namespace of a layer. */
export function layerOfPrefix(input: PictureInput, prefix: string): string | null {
  const row = input.modules.modules.find((one) => one.layer !== null && isUnder(one.name, prefix));
  if (row) {
    return row.layer;
  }
  const owner = input.layers.find((layer) =>
    (input.owned[layer] ?? []).some((space) => isUnder(prefix, space)),
  );
  return owner ?? null;
}

function cellOf(row: ModuleRow): Cell {
  return {
    name: row.name,
    files: row.files,
    uses: row.outgoing,
    usedBy: row.incoming,
    inCycle: row.in_cycle,
  };
}

/** The key of a pair of layers. */
export function pairKey(from: string, to: string): string {
  return `${from}${ARROW_ID_SEPARATOR}${to}`;
}

/** The violations of the layer rule, one group per pair of layers. */
function layerGroups(rules: RuleOut[]): Group[] {
  const groups = new Map<string, Group>();
  for (const rule of rules.filter((one) => one.kind === RULE_KIND.layers)) {
    for (const violation of rule.violations) {
      const [from, to] = [violation.from_layer ?? "", violation.to_layer ?? ""];
      const id = pairKey(from, to);
      const group = groups.get(id) ?? {
        id: RULE_KIND.layers + ARROW_ID_SEPARATOR + id,
        rule: RULE_KIND.layers,
        forbid: null,
        from,
        to,
        violations: [],
        edges: [],
        places: 0,
      };
      group.violations.push(violation);
      group.places += Math.max(1, violation.places.length);
      groups.set(id, group);
    }
  }
  return [...groups.values()];
}

/** One group for every `forbid` rule that is broken; `from` and `to` are the layers of its ends,
 * or the prefixes if no layer holds them. */
function forbidGroups(input: PictureInput): Group[] {
  return (input.rules?.rules ?? [])
    .filter((rule) => rule.kind === RULE_KIND.forbid && rule.violations.length > 0)
    .map((rule) => ({
      id: RULE_KIND.forbid + ARROW_ID_SEPARATOR + rule.id,
      rule: RULE_KIND.forbid,
      forbid: rule,
      from: layerOfPrefix(input, rule.from) ?? "",
      to: layerOfPrefix(input, rule.to) ?? "",
      violations: rule.violations,
      edges: [],
      places: rule.violations.reduce((sum, one) => sum + Math.max(1, one.places.length), 0),
    }));
}

/** What the dependency map knows about layering breaks that no rule listed (the arrow still has
 * a group, with the edges, so the panel can say something). */
function edgeGroups(input: PictureInput, known: Group[]): Group[] {
  const have = new Set(known.map((group) => pairKey(group.from, group.to)));
  const found = new Map<string, Group>();
  for (const one of input.modules.violations) {
    const key = pairKey(one.from_layer, one.to_layer);
    if (have.has(key)) {
      continue;
    }
    const group = found.get(key) ?? {
      id: CHIP.rule + ARROW_ID_SEPARATOR + key,
      rule: RULE_KIND.edges,
      forbid: null,
      from: one.from_layer,
      to: one.to_layer,
      violations: [],
      edges: [],
      places: 0,
    };
    group.edges.push(one.edge);
    group.places += one.edge.count;
    found.set(key, group);
  }
  return [...found.values()];
}

/** The number of references between two layers, summed from the edges between their modules. */
function sums(input: PictureInput, layerOf: Map<string, string | null>) {
  const counts = new Map<string, { count: number; breaks: boolean }>();
  for (const link of input.modules.links) {
    const [from, to] = [layerOf.get(link.from) ?? null, layerOf.get(link.to) ?? null];
    if (from === null || to === null || from === to) {
      continue;
    }
    const key = pairKey(from, to);
    const sum = counts.get(key) ?? { count: 0, breaks: false };
    counts.set(key, {
      count: sum.count + link.count,
      breaks: sum.breaks || link.violates_layering,
    });
  }
  return counts;
}

/** The arrows between layers: allowed unless a group of violations belongs to the pair. */
function arrowsOf(input: PictureInput, groups: Group[], layerOf: Map<string, string | null>) {
  const counts = sums(input, layerOf);
  const arrows = new Map<string, Arrow>();
  for (const [key, sum] of counts) {
    const [from, to] = key.split(ARROW_ID_SEPARATOR) as [string, string];
    arrows.set(key, { id: key, from, to, count: sum.count, violation: sum.breaks, group: null });
  }
  for (const group of groups.filter((one) => one.from !== "" && one.from !== one.to)) {
    const key = pairKey(group.from, group.to);
    const have = arrows.get(key);
    arrows.set(key, {
      id: key,
      from: group.from,
      to: group.to,
      count: have?.count ?? group.places,
      violation: true,
      group: have?.group ?? group.id,
    });
  }
  return [...arrows.values()].filter(
    (arrow) => input.layers.includes(arrow.from) && input.layers.includes(arrow.to),
  );
}

/** The chips of a band: the cycles whose modules all lie in it, and the rules broken inside it. */
function chipsOf(layer: string, input: PictureInput, groups: Group[]): Chip[] {
  const inBand = (name: string) =>
    input.modules.modules.find((row) => row.name === name)?.layer === layer;
  const cycles = input.modules.cycles
    .filter((ring) => ring.modules.length > 0 && ring.modules.every(inBand))
    .map((ring, at) => ({
      id: CHIP.cycle + ARROW_ID_SEPARATOR + layer + ARROW_ID_SEPARATOR + String(at),
      kind: CHIP.cycle,
      from: ring.modules[0] ?? "",
      to: ring.modules[1] ?? ring.modules[0] ?? "",
      count: ring.resolution[0]?.count ?? ring.edges[0]?.count ?? 0,
      group: null,
    }));
  const rules = groups
    .filter(
      (group) => group.rule === RULE_KIND.forbid && group.from === layer && group.to === layer,
    )
    .map((group) => ({
      id: group.id,
      kind: CHIP.rule,
      from: group.forbid?.from ?? group.from,
      to: group.forbid?.to ?? group.to,
      count: group.places,
      group: group.id,
    }));
  return [...cycles, ...rules];
}

/** The dashed links between the modules without a layer and the layers. */
function looseLinksOf(input: PictureInput, layerOf: Map<string, string | null>): LooseLink[] {
  const found = new Map<string, LooseLink>();
  for (const link of input.modules.links) {
    const [from, to] = [layerOf.get(link.from) ?? null, layerOf.get(link.to) ?? null];
    const one =
      from === null && to !== null
        ? { module: link.from, layer: to, direction: LINK.uses }
        : to === null && from !== null
          ? { module: link.to, layer: from, direction: LINK.usedBy }
          : null;
    if (one) {
      const key = [one.module, one.layer, one.direction].join(ARROW_ID_SEPARATOR);
      found.set(key, { ...one, count: (found.get(key)?.count ?? 0) + link.count });
    }
  }
  return [...found.values()];
}

/** The layers in the order of the picture with their row (ADR 0280): the rows outer first, then the
 * side lane; without levels every layer is a row of its own, in the order of the list. */
function standing(input: PictureInput): { name: string; row: number; side: boolean }[] {
  if (!input.levelRows) {
    return input.layers.map((name, row) => ({ name, row, side: false }));
  }
  const { rows, side } = input.levelRows;
  return [
    ...rows.flatMap((one, row) => one.names.map((name) => ({ name, row, side: false }))),
    ...side.map((name) => ({ name, row: rows.length, side: true })),
  ];
}

/** Puts the three answers together into what the picture shows. */
export function buildModel(input: PictureInput): PictureModel {
  const rows = input.modules.modules;
  const layerOf = new Map(rows.map((row) => [row.name, row.layer] as const));
  const forbid = forbidGroups(input);
  const layer = layerGroups(input.rules?.rules ?? []);
  const groups = [...layer, ...forbid, ...edgeGroups(input, [...layer, ...forbid])];
  const allowed = new Map(
    (input.rules?.rules ?? [])
      .flatMap((rule) => rule.allowed)
      .map((one) => [one.layer, one.may_use] as const),
  );
  const bands: Band[] = standing(input).map(({ name, row, side }) => ({
    name,
    mayUse: allowed.get(name) ?? null,
    cells: rows.filter((one) => one.layer === name).map(cellOf),
    chips: chipsOf(name, input, groups),
    row,
    side,
  }));
  return {
    bands,
    loose: sortedOptions(rows.filter((row) => row.layer === null).map(cellOf), (cell) => cell.name),
    looseLinks: looseLinksOf(input, layerOf),
    arrows: arrowsOf(input, groups, layerOf),
    groups,
    cycles: input.modules.cycles,
    left: input.modules.modules_more,
  };
}
