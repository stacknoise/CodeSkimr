import { createSignal } from "solid-js";
import { EXPLORER_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import { MODULE_KIND, NAMESPACE_KIND } from "../annotations/consts";
import { openInExplorer } from "../usages/usages";
import { COMMAND } from "./consts";

/** The symbol of the newest scan that `explorer.locate` found. */
interface Located {
  symbol: { id: number; kind: string } | null;
}

const [missing, setMissing] = createSignal<string | null>(null);

/** The name that the last jump could not find in the newest scan, `null` if it found it. */
export const jumpMissing = missing;
/** Forgets a failed jump. */
export const clearJump = () => setMissing(null);

/** Shows a symbol of a compared scan in the explorer. The ids of a scan do not hold in the newest
 * one, so the symbol is looked up by its name there; a symbol the newest scan does not have is
 * reported by `jumpMissing`. A namespace or module is a row of the tree. */
export async function showInExplorer(project: number, name: string, kind: string): Promise<void> {
  setMissing(null);
  if (kind === NAMESPACE_KIND || kind === MODULE_KIND) {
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
    });
  } catch {
    setMissing(name);
  }
}
