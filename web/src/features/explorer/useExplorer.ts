import { createEffect, createMemo, untrack } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { ROW, TYPE_KINDS } from "./consts";
import {
  currentMember,
  currentType,
  expandedRows,
  loadSymbol,
  loadSymbols,
  openRows,
  revealNested,
  setTreeCursor,
  treeCursor,
  selectType,
  symbolDetails,
  toggleRow,
  toggleType,
  treeFilter,
  treeOutline,
} from "./explorer";
import { buildRows, heldIds, revealKeys, typeKey, type TreeLabels, type TreeRow } from "./tree";
import type { MemberRow } from "./types";

function labels(): TreeLabels {
  return {
    noLayer: t(I18N_KEYS.EXPLORER_LAYER_OTHER),
    noNamespace: t(I18N_KEYS.EXPLORER_NAMESPACE_ROOT),
    fields: t(I18N_KEYS.EXPLORER_GROUP_FIELDS),
    methods: t(I18N_KEYS.EXPLORER_GROUP_METHODS),
    nested: t(I18N_KEYS.EXPLORER_GROUP_TYPES),
    aliases: t(I18N_KEYS.EXPLORER_GROUP_ALIASES),
  };
}

/** A click on a row. A type is shown first and folded on the second click; a layer, a namespace
 * and a group fold; a member is shown with its type. Nothing but a click on an already shown
 * type changes which rows are open (blueprint 15.4). */
export function activate(project: number, row: TreeRow): void {
  const shown = row.kind !== ROW.member && row.type === currentType() && currentMember() === null;
  if (row.kind === ROW.namespace && row.type !== null && !shown) {
    // The row of a module: shown first, folded on the second click, like a type.
    openRows([row.key]);
    void selectType(project, row.type, null);
    loadHeld(project, row);
  } else if (row.kind === ROW.namespace) {
    foldNamespace(project, row);
  } else if (row.type !== null && (row.kind === ROW.type || row.kind === ROW.member)) {
    if (shown) {
      void toggleType(project, row.type);
    } else {
      void selectType(project, row.type, row.member);
    }
  } else {
    toggleRow(row.key);
  }
}

/** Reads the symbols that hold the members of a namespace row, so its groups can show. */
function loadHeld(project: number, row: TreeRow): void {
  row.held.forEach((id) => void loadSymbol(project, id));
}

/** Opens or closes a namespace row; an opened one reads what it holds. */
function foldNamespace(project: number, row: TreeRow): void {
  if (toggleRow(row.key)) {
    loadHeld(project, row);
  }
}

/** The caret, `Right` and `Left`: opens or closes the row and leaves the selection. */
export function fold(project: number, row: TreeRow): void {
  if (row.kind === ROW.type && row.type !== null) {
    void toggleType(project, row.type);
  } else if (row.kind === ROW.namespace) {
    foldNamespace(project, row);
  } else {
    toggleRow(row.key);
  }
}

/** The rows of the tree and the cursor on them, with the reveal of the selection. */
function useTree() {
  const rows = createMemo<TreeRow[]>(() => {
    const outline = treeOutline();
    return outline
      ? buildRows(outline, expandedRows(), symbolDetails(), treeFilter(), labels())
      : [];
  });
  // A filter finds functions and constants by name, so the symbols that hold them are read.
  createEffect(() => {
    const outline = treeOutline();
    const project = activeProject();
    if (outline && project !== null && treeFilter().trim() !== "") {
      untrack(() => void loadSymbols(project, heldIds(outline)));
    }
  });
  const reveal = () => {
    const outline = treeOutline();
    const type = currentType();
    if (outline && type !== null) {
      const keys = revealKeys(outline, type);
      const last = keys.pop();
      openRows(keys);
      setTreeCursor(last ?? typeKey(type));
    }
  };
  return { rows, cursor: treeCursor, setCursor: setTreeCursor, reveal };
}

/** A click on a member of the table: a nested type is revealed in the tree, any other member is
 * shown with its type. */
export function pick(project: number, owner: number, member: MemberRow): void {
  if (TYPE_KINDS.includes(member.kind)) {
    void revealNested(project, owner, member.id);
  } else {
    void selectType(project, owner, member.id, true);
  }
}

/** Everything the explorer screen does with the tree and the table. */
export function useExplorer() {
  const tree = useTree();
  const withProject = (run: (project: number) => void) => {
    const project = activeProject();
    if (project !== null) {
      run(project);
    }
  };
  return {
    rows: tree.rows,
    cursor: tree.cursor,
    reveal: tree.reveal,
    actions: {
      onCursor: tree.setCursor,
      onReveal: tree.reveal,
      onActivate: (row: TreeRow) => {
        tree.setCursor(row.key);
        withProject((project) => activate(project, row));
      },
      onToggle: (row: TreeRow) => withProject((project) => fold(project, row)),
    },
    pickMember: (owner: number, member: MemberRow) =>
      withProject((project) => pick(project, owner, member)),
  };
}
