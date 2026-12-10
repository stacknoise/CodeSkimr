import { SCOPE_PATH_SEPARATOR } from "./consts";
import type { ScopeFolder } from "./scope";
import { matchesAll } from "../../shared/ui/textMatch";

/** The folder that holds `path`, or `null` for a folder in the project folder. */
function parentOf(path: string): string | null {
  const at = path.lastIndexOf(SCOPE_PATH_SEPARATOR);
  return at < 0 ? null : path.slice(0, at);
}

/** All folders above `path`, nearest first. */
function ancestorsOf(path: string): string[] {
  const found: string[] = [];
  for (let up = parentOf(path); up !== null; up = parentOf(up)) {
    found.push(up);
  }
  return found;
}

/** The folders that have a folder below them (they can be folded). */
export function foldable(folders: ScopeFolder[]): Set<string> {
  const parents = new Set<string>();
  for (const folder of folders) {
    ancestorsOf(folder.path).forEach((path) => parents.add(path));
  }
  return parents;
}

/** The folders that a search hits, plus every folder above a hit, so a hit is never orphaned. */
function withAncestors(folders: ScopeFolder[], terms: string[]): Set<string> {
  const keep = new Set<string>();
  for (const folder of folders) {
    if (matchesAll(folder.path, terms)) {
      keep.add(folder.path);
      ancestorsOf(folder.path).forEach((path) => keep.add(path));
    }
  }
  return keep;
}

/** The rows of the tree: with a search the hits and the folders above them (folding is ignored,
 * so a hit is always seen), without one every folder that no folded folder above it hides. */
export function visibleFolders(
  folders: ScopeFolder[],
  folded: ReadonlySet<string>,
  terms: string[],
): ScopeFolder[] {
  if (terms.length > 0) {
    const keep = withAncestors(folders, terms);
    return folders.filter((folder) => keep.has(folder.path));
  }
  return folders.filter((folder) => !ancestorsOf(folder.path).some((path) => folded.has(path)));
}
