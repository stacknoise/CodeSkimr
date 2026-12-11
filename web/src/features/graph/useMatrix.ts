import { createMemo, createSignal } from "solid-js";
import { currentLanguage } from "../../shared/i18n/i18n";
import { MATRIX_FOCUS_MAX, MATRIX_FOLD_FROM, MATRIX_KEYS } from "./consts";
import { readMatrixLook, type MatrixLook } from "./address";
import { graphData, modulesInfo } from "./graph";
import { rememberedView, startSelection } from "./matrixMemory";
import { buildMatrix, cellAt, type MatrixCell, type MatrixModel } from "./matrix";
import { focusKeys, foldMatrix, restrictMatrix, usedKeys } from "./matrixFold";

/** The next filled cell from `from` in the direction of a cursor key, `null` at the edge. */
export function neighbour(
  model: MatrixModel,
  from: MatrixCell,
  step: { row: number; column: number },
): MatrixCell | null {
  let row = model.modules.indexOf(from.from) + step.row;
  let column = model.modules.indexOf(from.to) + step.column;
  while (row >= 0 && column >= 0 && row < model.modules.length && column < model.modules.length) {
    const found = cellAt(model, model.modules[row] ?? "", model.modules[column] ?? "");
    if (found !== undefined) {
      return found;
    }
    row += step.row;
    column += step.column;
  }
  return null;
}

/** The selected cell, and the cursor keys that move it along rows and columns. */
function useSelection(model: () => MatrixModel) {
  const [chosen, setSelected] = createSignal<MatrixCell | null>(null);
  const [focusing, setFocusing] = createSignal(false);
  /** The selection that the drawn matrix still has: folding or a focus can take the cell away. */
  const selected = () => {
    const cell = chosen();
    return cell !== null && cellAt(model(), cell.from, cell.to) !== undefined ? cell : null;
  };
  const pick = (cell: MatrixCell | null) => {
    setFocusing(false);
    setSelected(cell);
  };
  const move = (key: string) => {
    const step = MATRIX_KEYS[key as keyof typeof MATRIX_KEYS];
    const from = selected();
    const next = step && from ? neighbour(model(), from, step) : null;
    if (next) {
      setFocusing(true);
      setSelected(next);
    }
    return next !== null;
  };
  return { selected, pick, focusing, move };
}

const rowsOf = () => modulesInfo()?.modules ?? [];
const linksOf = () => graphData()?.links ?? [];
const bandsOf = () => graphData()?.bands ?? [];

/** The matrix of all modules, for the numbers, the violations and the folders. */
function useFull() {
  return createMemo(() =>
    buildMatrix(rowsOf(), linksOf(), bandsOf(), { grouped: true, language: currentLanguage() }),
  );
}

/** The matrix of the modules whose layers are not folded away, in the order that keeps the folders
 * together when they are folded. */
function useBase(grouped: () => boolean, collapsed: () => string[], folded: () => boolean) {
  return createMemo(() =>
    buildMatrix(
      rowsOf().filter((row) => !collapsed().includes(row.layer ?? "")),
      linksOf(),
      bandsOf(),
      { grouped: grouped(), language: currentLanguage(), folded: folded() },
    ),
  );
}

/** The folding of the matrix by folders (ADR 0198): from `MATRIX_FOLD_FROM` modules on the matrix
 * starts folded, the user can change that; `open` holds the keys of the folders that are open. */
function useFolding(
  count: () => number,
  folders: () => Map<string, string>,
  start: { folded: boolean | null; open: readonly string[] },
) {
  const [chosenFold, setFold] = createSignal<boolean | null>(start.folded);
  const [open, setOpen] = createSignal<ReadonlySet<string>>(new Set(start.open));
  const folded = () => chosenFold() ?? count() >= MATRIX_FOLD_FROM;
  const toggle = (key: string) =>
    setOpen((now) => {
      const next = new Set(now);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  const reveal = (...names: string[]) =>
    setOpen((now) => new Set([...now, ...names.flatMap((name) => folders().get(name) ?? [])]));
  return {
    folded,
    chosenFold,
    setFold,
    open,
    toggle,
    reveal,
    openAll: () => setOpen(new Set(folders().values())),
    closeAll: () => setOpen(new Set<string>()),
  };
}

/** The switches of what the grid shows: layers, search, only used modules, zoom and focus. */
function useLook(start: MatrixLook) {
  const [grouped, setGrouped] = createSignal(start.grouped);
  const [query, setQuery] = createSignal(start.query);
  const [collapsed, setCollapsed] = createSignal<string[]>(start.collapsed);
  const [onlyUsed, setOnlyUsed] = createSignal(start.onlyUsed);
  const [zoom, setZoom] = createSignal(start.zoom);
  const [focus, setFocus] = createSignal<string | null>(start.focus);
  const toggle = (layer: string) =>
    setCollapsed((now) =>
      now.includes(layer) ? now.filter((one) => one !== layer) : [...now, layer],
    );
  return {
    ...{ grouped, setGrouped, query, setQuery, collapsed, toggle },
    ...{ onlyUsed, setOnlyUsed, zoom, setZoom, focus, setFocus },
  };
}

/** The matrix that is drawn: the modules, folded by folders or restricted to a focus. */
function useDrawn(
  look: ReturnType<typeof useLook>,
  folding: ReturnType<typeof useFolding>,
  base: () => MatrixModel,
) {
  return createMemo(() => {
    const kept = look.onlyUsed() ? restrictMatrix(base(), usedKeys(base())) : base();
    const name = look.focus();
    if (name !== null) return restrictMatrix(kept, focusKeys(kept, name, MATRIX_FOCUS_MAX));
    return folding.folded() ? foldMatrix(kept, folding.open()) : kept;
  });
}

/** The state of the matrix: grouping, folders, focus, zoom, search, selection and the matrix drawn. */
export function useMatrix(project: number) {
  const remembered = rememberedView(project);
  const start = readMatrixLook();
  const look = useLook(start);
  const full = useFull();
  const folding = useFolding(
    () => modulesInfo()?.modules.length ?? 0,
    () => full().folderOf,
    { folded: start.folded, open: remembered?.open ?? [] },
  );
  const base = useBase(look.grouped, look.collapsed, folding.folded);
  const model = useDrawn(look, folding, base);
  const matches = (name: string) => {
    const text = model().items.get(name)?.title ?? name;
    return (
      look.query() === "" || text.toLocaleLowerCase().includes(look.query().toLocaleLowerCase())
    );
  };
  const selection = useSelection(model);
  startSelection(model, selection.pick, remembered?.selected ?? null);
  return { ...look, ...selection, full, base, model, matches, folding, remembered };
}

export type MatrixState = ReturnType<typeof useMatrix>;
