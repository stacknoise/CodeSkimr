import { createSignal } from "solid-js";
import { EXPLORER_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import { NAMESPACE_KIND } from "../annotations/consts";
import { failed, type Failure } from "../explorer/failure";
import { openInExplorer } from "../usages/usages";
import { COMMAND, STATUS } from "./consts";

/** The symbol of the newest scan that `explorer.locate` found. */
interface Located {
  symbol: { id: number; kind: string } | null;
  /** The line where the symbol starts in the newest scan, counted from 1. */
  line: number | null;
}

const [missing, setMissing] = createSignal<string | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);

/** The name that the last jump could not find in the newest scan, `null` if it found it. */
export const jumpMissing = missing;
/** The failure of the last jump (the server did not answer or refused), `null` if it went well. It
 * is not "missing": the symbol may well be in the scan. */
export const jumpFailure = failure;
/** Forgets a failed jump. */
export function clearJump(): void {
  setMissing(null);
  setFailure(null);
}

/** Shows a symbol of the newest scan by its id, as a list of the newest scan has it (the files with
 * syntax errors): no lookup by name, so a name that several symbols carry cannot lead elsewhere. A
 * failed call is reported by `jumpFailure`. */
export async function showSymbolInExplorer(
  project: number,
  symbol: { id: number; name: string; kind: string; line?: number | null },
): Promise<void> {
  clearJump();
  try {
    await openInExplorer(project, {
      id: symbol.id,
      qualified_name: symbol.name,
      kind: symbol.kind,
      layer: null,
      line: symbol.line ?? null,
    });
  } catch (error) {
    setFailure(failed(error));
  }
}

/** The place of a usage inside its holder that a jump may hand to the code view, `undefined` for
 * none. The usage comes from the compared (older) snapshot while the explorer shows the newest
 * one: the holder may stand on another line there, so the line is given as the distance from the
 * first line of the holder. Only if the holder was not touched by the change (`not_touched`) does
 * its code, and so the distance in it, still stand (issue #1431). A holder that was changed, moved
 * or removed jumps without a line. */
export function lineToMark(usage: {
  line_in_holder?: number | null;
  status: string;
}): number | undefined {
  return usage.status === STATUS.notTouched ? (usage.line_in_holder ?? undefined) : undefined;
}

/** Shows a symbol of a compared scan in the explorer. The ids of a scan do not hold in the newest
 * one, so the symbol is looked up by its name there; a symbol the newest scan does not have is
 * reported by `jumpMissing`, a failed call by `jumpFailure`. A namespace or module is a row of the tree.
 * `line` is the line the code view marks and brings into view, if the place is a line of the newest
 * scan. `lineInHolder` is the same for a place of an older scan, as the distance below the start of
 * the symbol: the symbol of the newest scan tells where it starts, and it wins over `line`. */
export async function showInExplorer(
  project: number,
  name: string,
  kind: string,
  line: number | null = null,
  lineInHolder: number | null = null,
): Promise<void> {
  clearJump();
  if (kind === NAMESPACE_KIND) {
    requestFocus({ namespace: name });
    navigate(EXPLORER_ROUTE.path);
    return;
  }
  try {
    const found = await runCommand<Located>(COMMAND.locate, { project, name });
    if (found.symbol === null) {
      setMissing(name);
      return;
    }
    await openInExplorer(project, {
      id: found.symbol.id,
      qualified_name: name,
      kind: found.symbol.kind,
      layer: null,
      line: lineInHolder === null ? line : markedLine(found.line, lineInHolder),
    });
  } catch (error) {
    setFailure(failed(error));
  }
}

/** The line to mark: the start of the holder in the newest scan plus the distance of the usage. */
function markedLine(start: number | null, lineInHolder: number | null): number | null {
  return start === null || lineInHolder === null ? null : start + lineInHolder;
}
