import { BLOCK_REASON, type BlockReason, type BrowseFolder, PATH_SEPARATOR } from "./groupConsts";

/** One row of the tree of the dialog "Choose sub projects" (mock 107 B). */
export interface TreeRow {
  folder: BrowseFolder;
  /** The last part of the path; the browsed folder shows its own name. */
  name: string;
  /** Number of parts of the path; 0 for the browsed folder. */
  depth: number;
  hasChildren: boolean;
}

/** Why a folder cannot be chosen, or `null`. The rule is the one of the core
 * (`codeskimr_application::browse::blocked_by`): a taken folder blocks itself, everything below
 * it and everything above it. The browsed folder itself (empty path) is never a sub project. */
export function blockedBy(path: string, taken: readonly string[]): BlockReason | null {
  for (const by of taken) {
    if (by === path) {
      return { reason: BLOCK_REASON.same, by };
    }
    if (path.startsWith(by + PATH_SEPARATOR)) {
      return { reason: BLOCK_REASON.inside, by };
    }
    if (by.startsWith(path + PATH_SEPARATOR) || path === "") {
      return { reason: BLOCK_REASON.contains, by };
    }
  }
  return null;
}

/** The last part of a path; the root of the browse shows `rootName`. */
export function lastPart(path: string, rootName: string): string {
  return path === "" ? rootName : path.slice(path.lastIndexOf(PATH_SEPARATOR) + 1);
}

function depthOf(path: string): number {
  return path === "" ? 0 : path.split(PATH_SEPARATOR).length;
}

/** The rows that the tree shows: every folder whose ancestors are all open, or, with a filter,
 * every folder whose path holds the text. */
export function visibleRows(
  folders: readonly BrowseFolder[],
  open: ReadonlySet<string>,
  filter: string,
  rootName: string,
): TreeRow[] {
  const needle = filter.trim().toLowerCase();
  const hasChildren = (path: string) =>
    folders.some(
      (other) =>
        other.path !== path && (path === "" || other.path.startsWith(path + PATH_SEPARATOR)),
    );
  return folders
    .filter((folder) =>
      needle === ""
        ? isShown(folder.path, open)
        : folder.path.toLowerCase().includes(needle) && folder.path !== "",
    )
    .map((folder) => ({
      folder,
      name: lastPart(folder.path, rootName),
      depth: needle === "" ? depthOf(folder.path) : 1,
      hasChildren: needle === "" && hasChildren(folder.path),
    }));
}

/** Whether every folder above `path` is open (the browsed folder is always shown). */
function isShown(path: string, open: ReadonlySet<string>): boolean {
  if (path === "") {
    return true;
  }
  if (!open.has("")) {
    return false;
  }
  let at = path.lastIndexOf(PATH_SEPARATOR);
  while (at > 0) {
    if (!open.has(path.slice(0, at))) {
      return false;
    }
    at = path.lastIndexOf(PATH_SEPARATOR, at - 1);
  }
  return true;
}

/** The folders that carry a marker file, the suggestions of the dialog, that nothing blocks. */
export function suggestions(folders: readonly BrowseFolder[], taken: readonly string[]): string[] {
  const free: string[] = [];
  for (const folder of folders) {
    if (folder.suggested && blockedBy(folder.path, [...taken, ...free]) === null) {
      free.push(folder.path);
    }
  }
  return free;
}

/** The folders that are open when the tree appears: the browsed folder and every folder above a
 * suggestion, so that the suggestions can be seen. */
export function initialOpen(folders: readonly BrowseFolder[]): Set<string> {
  const open = new Set([""]);
  for (const folder of folders.filter((found) => found.suggested)) {
    let at = folder.path.lastIndexOf(PATH_SEPARATOR);
    while (at > 0) {
      open.add(folder.path.slice(0, at));
      at = folder.path.lastIndexOf(PATH_SEPARATOR, at - 1);
    }
  }
  return open;
}
