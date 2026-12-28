import { INNER, ITEM, MATRIX_STEPS } from "./consts";
import { cellAt, groupsOf, largest, type MatrixCell, type MatrixModel } from "./matrix";
import { splitName, type MatrixItem } from "./matrixNames";

/** The row of a folder: closed it is one row with the sum of its modules, open it is a head. */
function folderItem(key: string, module: MatrixItem, path: string, size: number): MatrixItem {
  const { path: above, short } = splitName(path, module.file);
  return {
    key,
    label: short,
    path: above,
    title: path,
    kind: ITEM.folder,
    layer: module.layer,
    file: module.file,
    size,
    indent: false,
    inner: null,
  };
}

/** The sizes of the folders of a model: how many modules each holds. */
function sizesOf(model: MatrixModel): Map<string, number> {
  const sizes = new Map<string, number>();
  model.folderOf.forEach((key) => sizes.set(key, (sizes.get(key) ?? 0) + 1));
  return sizes;
}

/** The rows of the folded matrix: a module that is in no folder, one row for a closed folder, and for
 * an open one its head and then its modules. Also tells which closed folder holds which module. */
function foldedRows(model: MatrixModel, open: ReadonlySet<string>) {
  const sizes = sizesOf(model);
  const keys: string[] = [];
  const items = new Map<string, MatrixItem>();
  const owner = new Map<string, string>();
  for (const name of model.modules) {
    const module = model.items.get(name);
    const folder = model.folderOf.get(name);
    if (module === undefined) continue;
    if (folder === undefined) {
      keys.push(name);
      items.set(name, module);
      continue;
    }
    const first = !items.has(folder);
    const head = folderItem(folder, module, module.path, sizes.get(folder) ?? 1);
    if (first) {
      keys.push(folder);
      items.set(folder, open.has(folder) ? { ...head, kind: ITEM.open } : head);
    }
    if (open.has(folder)) {
      keys.push(name);
      items.set(name, { ...module, indent: true });
    } else {
      owner.set(name, folder);
    }
  }
  withInner(items, model, owner);
  return { keys, items, owner };
}

/** What a closed folder hides: the worst relation between two of its own modules. */
function withInner(
  items: Map<string, MatrixItem>,
  model: MatrixModel,
  owner: ReadonlyMap<string, string>,
): void {
  for (const [from, line] of model.cells) {
    for (const [to, cell] of line) {
      const folder = owner.get(from);
      const head = folder === undefined || owner.get(to) !== folder ? undefined : items.get(folder);
      if (head === undefined) continue;
      if (cell.violation) head.inner = INNER.violation;
      else if (cell.cycle && head.inner === null) head.inner = INNER.cycle;
    }
  }
}

/** The cells between the rows of the folded matrix: the uses of the modules of a closed folder are
 * added up, uses inside one folder are left out. */
function foldedCells(model: MatrixModel, owner: ReadonlyMap<string, string>) {
  const sums = new Map<string, Map<string, MatrixCell>>();
  for (const [from, line] of model.cells) {
    for (const [to, cell] of line) {
      const row = owner.get(from) ?? from;
      const column = owner.get(to) ?? to;
      if (row === column) continue;
      const have = sums.get(row) ?? new Map<string, MatrixCell>();
      const now = have.get(column);
      have.set(column, {
        from: row,
        to: column,
        count: (now?.count ?? 0) + cell.count,
        violation: (now?.violation ?? false) || cell.violation,
        cycle: (now?.cycle ?? false) || cell.cycle,
        step: 1,
      });
      sums.set(row, have);
    }
  }
  return withSteps(sums);
}

/** Sets the step of the colour ramp of every cell, from the largest count among them. */
function withSteps(cells: Map<string, Map<string, MatrixCell>>) {
  const most = largest(
    [...cells.values()].flatMap((line) => [...line.values()].map((cell) => cell.count)),
    1,
  );
  cells.forEach((line) =>
    line.forEach((cell) => {
      cell.step = Math.max(1, Math.ceil((cell.count / most) * MATRIX_STEPS));
    }),
  );
  return cells;
}

/** Folds the matrix by folders: the folders in `open` show their modules, every other folder is one row
 * and one column (ADR 0198, mock 85). `model` is the matrix of the modules, ordered folder by folder. */
export function foldMatrix(model: MatrixModel, open: ReadonlySet<string>): MatrixModel {
  const { keys, items, owner } = foldedRows(model, open);
  return {
    modules: keys,
    groups: groupsOf(keys.map((key) => ({ layer: items.get(key)?.layer ?? null }))),
    cells: foldedCells(model, owner),
    items,
    owner,
    folderOf: model.folderOf,
    ...(model.ranks === undefined ? {} : { ranks: model.ranks }),
  };
}

/** The matrix with only the rows and columns in `keep`; the colour steps are set again for what is left. */
export function restrictMatrix(model: MatrixModel, keep: ReadonlySet<string>): MatrixModel {
  const modules = model.modules.filter((key) => keep.has(key));
  const cells = new Map<string, Map<string, MatrixCell>>();
  for (const [from, line] of model.cells) {
    if (!keep.has(from)) continue;
    const kept = new Map(
      [...line].filter(([to]) => keep.has(to)).map(([to, cell]) => [to, { ...cell }]),
    );
    if (kept.size > 0) cells.set(from, kept);
  }
  const layers = modules.map((key) => ({ layer: model.items.get(key)?.layer ?? null }));
  return { ...model, modules, groups: groupsOf(layers), cells: withSteps(cells) };
}

/** The modules that take part in some relation of the matrix, as a row or as a column. */
export function usedKeys(model: MatrixModel): Set<string> {
  const used = new Set<string>();
  model.cells.forEach((line, from) => {
    used.add(from);
    line.forEach((_, to) => used.add(to));
  });
  return used;
}

/** The module `focus`, and the modules that use it or that it uses, the strongest first up to `limit`. */
export function focusKeys(model: MatrixModel, focus: string, limit: number): Set<string> {
  const strength = (key: string) =>
    (cellAt(model, key, focus)?.count ?? 0) + (cellAt(model, focus, key)?.count ?? 0);
  const near = model.modules
    .filter((key) => key !== focus && strength(key) > 0)
    .sort((left, right) => strength(right) - strength(left))
    .slice(0, Math.max(0, limit - 1));
  return new Set([focus, ...near]);
}
