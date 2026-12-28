import { moduleLabel } from "../../shared/i18n/moduleName";
import { ITEM, MATRIX_LANE_ORDER, MATRIX_STEPS } from "./consts";
import { foldersOf, splitName, type Folder, type MatrixItem } from "./matrixNames";
import type { LayerBand, LayerLink, ModuleRow } from "./types";

/** One filled cell of the matrix: the module of the row uses the module of the column. */
export interface MatrixCell {
  from: string;
  to: string;
  count: number;
  violation: boolean;
  cycle: boolean;
  /** The step of the colour ramp, from 1 for the fewest uses to `MATRIX_STEPS` for the most. */
  step: number;
}

/** A run of neighbouring modules of one layer. */
export interface MatrixGroup {
  layer: string | null;
  start: number;
  size: number;
}

/** The matrix as it is drawn: the modules in their order, the groups and the filled cells. */
export interface MatrixModel {
  /** The keys of the rows and columns: a module name, or the key of a folder. */
  modules: string[];
  groups: MatrixGroup[];
  cells: Map<string, Map<string, MatrixCell>>;
  /** What each key stands for (name and path apart, layer, kind). */
  items: Map<string, MatrixItem>;
  /** The key of the closed folder that holds a module; a module that stands for itself is not in it. */
  owner: Map<string, string>;
  /** The key of the folder of every module that is in one, open or closed. */
  folderOf: Map<string, string>;
  /** The row of the layers that stand in a row of the map, by name (ADR 0280): two groups side by side with the same
   * number are peers. Left out, no group is a peer of another. */
  ranks?: ReadonlyMap<string, number>;
}

/** The largest of the numbers, or `floor` for none or smaller ones; a loop, because a spread of
 * tens of thousands of numbers into `Math.max` throws a `RangeError`. */
export function largest(values: readonly number[], floor = 0): number {
  return values.reduce((most, value) => (value > most ? value : most), floor);
}

/** The depth of each module: 0 for one that uses nothing, else one more than the deepest module it
 * uses. The modules of a ring share one depth (the ring counts as one module). */
export function depthsOf(
  names: readonly string[],
  links: readonly LayerLink[],
): Map<string, number> {
  const uses = new Map<string, string[]>(names.map((name) => [name, []]));
  links.forEach((link) => uses.get(link.from)?.push(link.to));
  const ring = ringsOf(names, uses);
  const depth = new Map<number, number>();
  const visit = (id: number): number => {
    const known = depth.get(id);
    if (known !== undefined) {
      return known;
    }
    depth.set(id, 0);
    const members = names.filter((name) => ring.get(name) === id);
    const below = members
      .flatMap((name) => uses.get(name) ?? [])
      .map((used) => ring.get(used) ?? id)
      .filter((other) => other !== id)
      .map(visit);
    const found = below.length === 0 ? 0 : largest(below) + 1;
    depth.set(id, found);
    return found;
  };
  return new Map(names.map((name) => [name, visit(ring.get(name) ?? 0)]));
}

/** Takes the modules of one ring off the stack, down to the module `name` that opened it, and
 * numbers them `id`. */
function popRing(stack: string[], ring: Map<string, number>, name: string, id: number): void {
  let member: string | undefined;
  do {
    member = stack.pop();
    if (member !== undefined) {
      ring.set(member, id);
    }
  } while (member !== undefined && member !== name);
}

/** The ring (strongly connected component) of each module, numbered; Tarjan's algorithm. */
function ringsOf(names: readonly string[], uses: Map<string, string[]>): Map<string, number> {
  const index = new Map<string, number>();
  const low = new Map<string, number>();
  const stack: string[] = [];
  const ring = new Map<string, number>();
  let counter = 0;
  let rings = 0;
  const visit = (name: string): void => {
    index.set(name, counter);
    low.set(name, counter);
    counter += 1;
    stack.push(name);
    for (const next of uses.get(name) ?? []) {
      if (!index.has(next)) {
        visit(next);
        low.set(name, Math.min(low.get(name) ?? 0, low.get(next) ?? 0));
      } else if (!ring.has(next)) {
        low.set(name, Math.min(low.get(name) ?? 0, index.get(next) ?? 0));
      }
    }
    if (low.get(name) === index.get(name)) {
      popRing(stack, ring, name, rings);
      rings += 1;
    }
  };
  for (const name of names) {
    if (!index.has(name)) {
      visit(name);
    }
  }
  return ring;
}

/** The order of the layers: the deepest one (the one the others use) first, the layers of the side lane after the
 * last row; a module of no layer comes last. The rank counts from the top layer, as the bands of the map do. */
function layerOrder(layer: string | null, bands: readonly LayerBand[]): number {
  const band = bands.find((one) => one.name === layer);
  if (band === undefined) return Number.MAX_SAFE_INTEGER;
  return band.lane === true ? MATRIX_LANE_ORDER + band.rank : -band.rank;
}

/** The rows of the map by layer name; the layers of the side lane have no row. */
export function ranksOf(bands: readonly LayerBand[]): Map<string, number> {
  return new Map(bands.filter((band) => band.lane !== true).map((band) => [band.name, band.rank]));
}

/** How the modules are ordered: in groups of their layer (or not), by the sort rules of a
 * language, and with the modules of a folder kept together when `folded`. */
export interface MatrixOrder {
  grouped: boolean;
  language: string;
  folded?: boolean;
}

/** The modules in the order of the matrix: grouped by layer (if asked), inside a group by depth,
 * then by name; with no grouping by depth and name only. With `folded` the modules of a folder stay
 * together: the folders and the single modules are ordered by the least depth they hold. */
export function orderOf(
  rows: readonly ModuleRow[],
  links: readonly LayerLink[],
  bands: readonly LayerBand[],
  { grouped, language, folded = false }: MatrixOrder,
): ModuleRow[] {
  const depth = depthsOf(
    rows.map((row) => row.name),
    links,
  );
  const folders = folded ? foldersOf(rows) : new Map<string, Folder>();
  const unit = (row: ModuleRow): string => folders.get(row.name)?.key ?? row.name;
  const leader = (row: ModuleRow): string => folders.get(row.name)?.path ?? row.name;
  const least = new Map<string, number>();
  rows.forEach((row) =>
    least.set(unit(row), Math.min(least.get(unit(row)) ?? Infinity, depth.get(row.name) ?? 0)),
  );
  const level = (row: ModuleRow) => (grouped ? layerOrder(row.layer, bands) : 0);
  // The modules of two peer layers stay apart: the layers follow in the order of the list.
  const listed = (row: ModuleRow) =>
    grouped ? bands.findIndex((one) => one.name === row.layer) : 0;
  const byDepth = (row: ModuleRow) => depth.get(row.name) ?? 0;
  return [...rows].sort(
    (left, right) =>
      level(left) - level(right) ||
      listed(left) - listed(right) ||
      (least.get(unit(left)) ?? 0) - (least.get(unit(right)) ?? 0) ||
      leader(left).localeCompare(leader(right), language) ||
      unit(left).localeCompare(unit(right), language) ||
      byDepth(left) - byDepth(right) ||
      left.name.localeCompare(right.name, language),
  );
}

/** Whether the group at `at` stands next to the one above it in the same row of the map, so that the line between
 * them is a division between peers and no step down (ADR 0280). */
export function isPeerGroup(model: MatrixModel, at: number): boolean {
  const above = model.groups[at - 1];
  const group = model.groups[at];
  if (model.ranks === undefined || above?.layer == null || group?.layer == null) return false;
  const rank = model.ranks.get(group.layer);
  return rank !== undefined && rank === model.ranks.get(above.layer);
}

/** The runs of neighbouring modules of one layer. */
export function groupsOf(ordered: readonly { layer: string | null }[]): MatrixGroup[] {
  const groups: MatrixGroup[] = [];
  ordered.forEach((row, at) => {
    const last = groups[groups.length - 1];
    if (last !== undefined && last.layer === row.layer) {
      last.size += 1;
    } else {
      groups.push({ layer: row.layer, start: at, size: 1 });
    }
  });
  return groups;
}

/** The row of one module: its short name and its path apart. */
function moduleItem(row: ModuleRow): MatrixItem {
  const { path, short } = splitName(row.name, row.is_file);
  return {
    key: row.name,
    label: moduleLabel(short),
    path,
    title: moduleLabel(row.name),
    file: row.is_file === true,
    kind: ITEM.module,
    layer: row.layer,
    size: 1,
    indent: false,
    inner: null,
  };
}

/** Builds the matrix of the modules `rows` from the dependencies `links` between them. */
export function buildMatrix(
  rows: readonly ModuleRow[],
  links: readonly LayerLink[],
  bands: readonly LayerBand[],
  order: MatrixOrder,
): MatrixModel {
  const ordered = orderOf(rows, links, bands, order);
  const known = new Set(ordered.map((row) => row.name));
  const shown = links.filter((link) => known.has(link.from) && known.has(link.to));
  const most = largest(
    shown.map((link) => link.count),
    1,
  );
  const cells = new Map<string, Map<string, MatrixCell>>();
  for (const link of shown) {
    const line = cells.get(link.from) ?? new Map<string, MatrixCell>();
    line.set(link.to, {
      from: link.from,
      to: link.to,
      count: link.count,
      violation: link.violates_layering,
      cycle: link.in_cycle,
      step: Math.max(1, Math.ceil((link.count / most) * MATRIX_STEPS)),
    });
    cells.set(link.from, line);
  }
  return {
    modules: ordered.map((row) => row.name),
    groups: groupsOf(ordered),
    cells,
    items: new Map(ordered.map((row) => [row.name, moduleItem(row)])),
    owner: new Map(),
    folderOf: new Map([...foldersOf(rows)].map(([name, folder]) => [name, folder.key])),
    ranks: ranksOf(bands),
  };
}

/** The cell of a row and a column, `undefined` where the row uses nothing of the column. */
export function cellAt(model: MatrixModel, from: string, to: string): MatrixCell | undefined {
  return model.cells.get(from)?.get(to);
}

/** The matrix as a table in Markdown: the modules as heads, the number of uses in the filled cells. */
export function matrixMarkdown(
  model: MatrixModel,
  corner: string,
  pieces: { bar: string; edge: string; end: string; rule: string; newline: string; empty: string },
): string {
  const line = (cells: readonly string[]) => pieces.edge + cells.join(pieces.bar) + pieces.end;
  const name = (key: string) => model.items.get(key)?.title ?? key;
  const head = line([corner, ...model.modules.map(name)]);
  const rule = line(["", ...model.modules].map(() => pieces.rule));
  const body = model.modules.map((from) =>
    line([
      name(from),
      ...model.modules.map((to) => String(cellAt(model, from, to)?.count ?? pieces.empty)),
    ]),
  );
  return [head, rule, ...body].join(pieces.newline);
}

/** The filled cells, in the order of the rows and columns. */
export function filledCells(model: MatrixModel): MatrixCell[] {
  return model.modules.flatMap((from) =>
    model.modules.flatMap((to) => cellAt(model, from, to) ?? []),
  );
}

/** The cells that break the layers. */
export function violationsOf(model: MatrixModel): MatrixCell[] {
  return filledCells(model).filter((cell) => cell.violation);
}

/** The numbers of the line under the heading. The cycles are the rings of the answer (`cycles`), not
 * the cells on a ring. */
export function summaryOf(model: MatrixModel, cycles: number) {
  const cells = filledCells(model);
  return {
    modules: model.modules.length,
    relations: cells.length,
    violations: cells.filter((cell) => cell.violation).length,
    cycles,
  };
}
