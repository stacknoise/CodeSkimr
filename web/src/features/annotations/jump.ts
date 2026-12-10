import { clearJump, jumpFailure, jumpMissing, showInExplorer } from "../change/jump";
import type { Target } from "./types";

/** Shows a symbol of an annotation in the explorer, looked up by its whole qualified name in the
 * newest scan (`explorer.locate`, issue 517); a namespace or module opens its row of the tree.
 * Returns `false` if the newest scan does not hold it (a symbol that is gone) or the call failed. */
export async function showTarget(project: number, target: Target): Promise<boolean> {
  await showInExplorer(project, target.name, target.kind);
  const found = jumpMissing() === null && jumpFailure() === null;
  clearJump();
  return found;
}
