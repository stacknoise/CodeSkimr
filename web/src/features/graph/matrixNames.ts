import {
  FOLDER_KEY,
  FOLDER_KEY_JOIN,
  FOLDER_MIN,
  INNER,
  ITEM,
  FILE_SEPARATORS,
  NAME_SEPARATORS,
  NO_CUT,
} from "./consts";
import type { ModuleRow } from "./types";

/** A qualified name cut into the path in front of it and its own, short name. */
export interface NameParts {
  path: string;
  short: string;
}

/** What a row of the matrix stands for (see `ITEM`): one module, a closed folder, an open folder's head. */
export interface MatrixItem {
  key: string;
  /** The short name: a module's own name, or the last part of a folder's path. */
  label: string;
  /** The path in front of the label, shown beside it in grey. */
  path: string;
  /** The full name, the text of the tooltip. */
  title: string;
  /** The name is a file path. */
  file: boolean;
  kind: (typeof ITEM)[keyof typeof ITEM];
  layer: string | null;
  /** The number of modules a folder holds; 1 for a module. */
  size: number;
  /** A module inside an open folder. */
  indent: boolean;
  /** What a closed folder hides: a violation or a cycle between its own modules, else `null`. */
  inner: (typeof INNER)[keyof typeof INNER] | null;
}

/** The folder of a module: the key that all its modules share, its path and the number of modules. */
export interface Folder {
  key: string;
  path: string;
  layer: string | null;
  size: number;
  file: boolean;
}

/** Cuts a qualified name at its last separator: `a.b.c` is the path `a.b` and the name `c`. A name
 * with no separator, or one that ends with it, has no path. */
export function splitName(name: string, file = false): NameParts {
  const cut = (file ? FILE_SEPARATORS : NAME_SEPARATORS)
    .map((separator) => ({
      at: name.lastIndexOf(separator),
      width: separator.length,
    }))
    .reduce((best, one) => (one.at > best.at ? one : best), NO_CUT);
  if (cut.at <= 0 || cut.at + cut.width >= name.length) {
    return { path: "", short: name };
  }
  return { path: name.slice(0, cut.at), short: name.slice(cut.at + cut.width) };
}

/** The key of the folder of a path in a layer. */
export function folderKey(layer: string | null, path: string): string {
  return FOLDER_KEY + (layer ?? "") + FOLDER_KEY_JOIN + path;
}

/** The folders of the modules: every module whose path is shared by at least `FOLDER_MIN` modules of
 * its layer is in the folder of that path; the others stand for themselves and are not in the map. */
export function foldersOf(rows: readonly ModuleRow[]): Map<string, Folder> {
  const groups = new Map<string, ModuleRow[]>();
  for (const row of rows) {
    const { path } = splitName(row.name, row.is_file);
    if (path !== "") {
      const key = folderKey(row.layer, path);
      groups.set(key, [...(groups.get(key) ?? []), row]);
    }
  }
  const found = new Map<string, Folder>();
  for (const [key, members] of groups) {
    if (members.length >= FOLDER_MIN) {
      const first = members[0];
      const path = first === undefined ? "" : splitName(first.name, first.is_file).path;
      members.forEach((row) =>
        found.set(row.name, {
          key,
          path,
          layer: row.layer,
          size: members.length,
          file: row.is_file === true,
        }),
      );
    }
  }
  return found;
}
