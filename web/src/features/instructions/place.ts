import { runCommand } from "../../shared/api/commands";
import { MODULE_KIND, NAME_BOUNDARY, NAMESPACE_KIND } from "../annotations/consts";
import { COMMAND, KEY_SEPARATOR, SCOPE_KIND, STATUS } from "./consts";
import { instructions } from "./store";

/** Kinds of a row of the tree that name a module: an instruction for a module is written for it. */
const MODULE_ROW_KINDS: readonly string[] = [MODULE_KIND, NAMESPACE_KIND];
import type { Instruction, PlaceAsk, PlaceOut } from "./types";

/** The place of a symbol of the explorer: its name, the module the server named for it (none
 * if it has no module) and the file it is declared in. */
export function placeOfSymbol(symbol: string, module: string | undefined, path: string): PlaceAsk {
  return { symbol, path, ...(module === undefined ? {} : { module }) };
}

/** Reads what applies to one place of a project. */
export function readPlace(project: number, place: PlaceAsk): Promise<PlaceOut> {
  return runCommand<PlaceOut>(COMMAND.forPlace, { project, ...place });
}

/** The key of a place that an instruction is written for. */
function placeKey(kind: string, name: string): string {
  return `${kind}${KEY_SEPARATOR}${name}`;
}

let indexed: { rows: readonly Instruction[]; keys: Set<string>; modules: string[] } | null = null;

/** The places that an approved instruction is written for (a symbol or a module), as of the last
 * read of the list. Only an approved text counts: the dot says where something holds. */
function writtenPlaces(): { keys: Set<string>; modules: string[] } {
  const rows = instructions();
  if (indexed === null || indexed.rows !== rows) {
    const approved = rows.filter((one) => one.status === STATUS.approved);
    const keys = approved.map((one) => placeKey(one.scope.kind, one.scope.name));
    const modules = approved
      .filter((one) => one.scope.kind === SCOPE_KIND.module)
      .map((one) => one.scope.name);
    indexed = { rows, keys: new Set(keys), modules };
  }
  return indexed;
}

/** Whether an approved instruction is written for exactly this row of the tree: a symbol row of
 * that name, or a module (namespace) row of that name. The panel shows what covers a place; the
 * dot shows where something is written. Decided from the list, the server does not count. */
export function hasInstruction(row: { kind: string; name: string } | null): boolean {
  if (row === null) {
    return false;
  }
  const scope = MODULE_ROW_KINDS.includes(row.kind) ? SCOPE_KIND.module : SCOPE_KIND.symbol;
  return writtenPlaces().keys.has(placeKey(scope, row.name));
}

/** Whether an approved instruction for a module above the row applies to it (issue 1179): the
 * name of the row continues the name of the module after a `.` or `:`. A row that has one of its
 * own does not count here; the dot of a row shows its own first. */
export function hasInstructionAbove(row: { kind: string; name: string } | null): boolean {
  if (row === null) {
    return false;
  }
  return writtenPlaces().modules.some(
    (module) => row.name.startsWith(module) && NAME_BOUNDARY.test(row.name.slice(module.length)),
  );
}
