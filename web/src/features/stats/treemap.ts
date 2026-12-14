import {
  CODE_MAP,
  CODE_MAP_BANDS,
  MAP_ROOT,
  MAP_TOP_GROUP,
  NAME_CUT,
  NOT_FOUND,
  PARENT_STEP,
  GROUP_FIELD,
  REST_FIELD,
  PATH_SEPARATOR,
} from "./consts";
import type { MapFile } from "./types";

/** A place in the picture. */
export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** One area of a layout: the thing it stands for and its place. */
export interface Placed<Item> {
  item: Item;
  rect: Rect;
}

/** The worst ratio of long side to short side in a row of areas laid along a side of `side`. */
function worst(sizes: readonly number[], side: number): number {
  const sum = sizes.reduce((total, size) => total + size, 0);
  const top = Math.max(...sizes);
  const bottom = Math.min(...sizes);
  return Math.max((side * side * top) / (sum * sum), (sum * sum) / (side * side * bottom));
}

/** Lays one row along the short side of the free rectangle and returns the rest of it. */
function layRow<Item>(
  row: readonly { item: Item; area: number }[],
  free: Rect,
  out: Placed<Item>[],
): Rect {
  const sum = row.reduce((total, entry) => total + entry.area, 0);
  const wide = free.width >= free.height;
  if (Math.min(free.width, free.height) <= 0 || sum <= 0) {
    return free;
  }
  const thickness = wide ? sum / free.height : sum / free.width;
  let at = wide ? free.y : free.x;
  for (const entry of row) {
    const length = entry.area / thickness;
    out.push({
      item: entry.item,
      rect: wide
        ? { x: free.x, y: at, width: thickness, height: length }
        : { x: at, y: free.y, width: length, height: thickness },
    });
    at += length;
  }
  return wide
    ? { x: free.x + thickness, y: free.y, width: free.width - thickness, height: free.height }
    : { x: free.x, y: free.y + thickness, width: free.width, height: free.height - thickness };
}

/** Squarified treemap (Bruls, Huizing, van Wijk): lays the items, largest first, so that the
 * areas are as square as possible. The area of an item is its `size` share of `rect`. */
export function squarify<Item>(
  items: readonly { item: Item; size: number }[],
  rect: Rect,
): Placed<Item>[] {
  const wanted = items.filter((entry) => entry.size > 0);
  const total = wanted.reduce((sum, entry) => sum + entry.size, 0);
  const out: Placed<Item>[] = [];
  if (total <= 0 || rect.width <= 0 || rect.height <= 0) {
    return out;
  }
  const scale = (rect.width * rect.height) / total;
  const queue = wanted
    .map((entry) => ({ item: entry.item, area: entry.size * scale }))
    .sort((a, b) => b.area - a.area);
  let free = rect;
  let row: { item: Item; area: number }[] = [];
  for (const entry of queue) {
    const side = Math.min(free.width, free.height);
    const better =
      row.length === 0 ||
      worst(
        [...row, entry].map((each) => each.area),
        side,
      ) <=
        worst(
          row.map((each) => each.area),
          side,
        );
    if (better) {
      row.push(entry);
    } else {
      free = layRow(row, free, out);
      row = [entry];
    }
  }
  if (row.length > 0) {
    layRow(row, free, out);
  }
  return out;
}

/** A folder of the map with its files and the complexity of its files, weighted by their lines. */
export interface Group {
  name: string;
  loc: number;
  complexity: number;
  files: MapFile[];
}

/** Several small areas that are drawn as one: how many, their lines, their highest complexity. */
export interface Rest {
  count: number;
  loc: number;
  complexity: number;
  /** The bundled areas themselves, so that a click can lay them out on their own. */
  items: (MapFile | Group)[];
}

/** What the map shows in an area: a file, or the bundle of the small ones. */
export type Tile = MapFile | Rest;

/** Whether a tile is the bundle of small areas. */
export function isRest(tile: Tile | Group): tile is Rest {
  return REST_FIELD in tile;
}

/** The groups of files that `keyOf` names, in the order of their first file. */
function collect(files: readonly MapFile[], keyOf: (file: MapFile) => string): Group[] {
  const byName = new Map<string, Group>();
  const weights = new Map<string, number>();
  for (const file of files) {
    const name = keyOf(file);
    const group = byName.get(name) ?? { name, loc: 0, complexity: 0, files: [] };
    group.loc += file.loc;
    group.files.push(file);
    weights.set(name, (weights.get(name) ?? 0) + file.loc * file.complexity);
    byName.set(name, group);
  }
  for (const group of byName.values()) {
    group.complexity = group.loc > 0 ? Math.round((weights.get(group.name) ?? 0) / group.loc) : 0;
  }
  return [...byName.values()];
}

/** The group of a file with the lines of all its files. */
export function groupsOf(files: readonly MapFile[]): Group[] {
  return collect(files, (file) => file.group);
}

/** The part of a path below a folder. */
function below(path: string, folder: string): string {
  return folder === MAP_TOP_GROUP ? path : path.slice(folder.length + PATH_SEPARATOR.length);
}

/** The files of a folder, at any depth; the root folder holds all of them. */
export function filesIn(files: readonly MapFile[], folder: string): MapFile[] {
  if (folder === MAP_ROOT) {
    return [...files];
  }
  return files.filter(
    (file) => file.group === folder || file.path.startsWith(`${folder}${PATH_SEPARATOR}`),
  );
}

/** The folders shown inside a folder: its subfolders, and the files lying directly in it as a
 * group of the folder's own name. The root shows the groups of the files. */
export function folderGroups(files: readonly MapFile[], folder: string): Group[] {
  if (folder === MAP_ROOT) {
    return groupsOf(files);
  }
  return collect(filesIn(files, folder), (file) => {
    const rest = below(file.path, folder);
    const cut = rest.indexOf(PATH_SEPARATOR);
    if (cut === NOT_FOUND) {
      return folder;
    }
    const sub = rest.slice(0, cut);
    return folder === MAP_TOP_GROUP ? sub : `${folder}${PATH_SEPARATOR}${sub}`;
  });
}

/** Whether a folder shows something of its own: more than one group, or files lying directly in it. */
function branches(files: readonly MapFile[], folder: string): boolean {
  const groups = folderGroups(files, folder);
  return groups.length !== 1 || groups[0]?.name === folder;
}

/** The folder to show when `folder` is opened: a folder with nothing but one subfolder is passed. */
export function enterFolder(files: readonly MapFile[], folder: string): string {
  let at = folder;
  while (at !== MAP_ROOT && !branches(files, at)) {
    at = folderGroups(files, at)[0]?.name ?? MAP_ROOT;
  }
  return at;
}

/** All folders on the way to a folder, the root first. */
function prefixes(folder: string): string[] {
  const parts = folder === MAP_ROOT ? [] : folder.split(PATH_SEPARATOR);
  return [MAP_ROOT, ...parts.map((_, index) => parts.slice(0, index + 1).join(PATH_SEPARATOR))];
}

/** Whether the overview shows folders below `prefix`, so that `prefix` itself is no step of its own. */
function insideGroup(files: readonly MapFile[], prefix: string): boolean {
  return groupsOf(files).some((group) => group.name.startsWith(`${prefix}${PATH_SEPARATOR}`));
}

/** The way from the root to a folder, without the folders that only lead to one subfolder and
 * without the folders that the overview cuts into groups. */
export function crumbsOf(files: readonly MapFile[], folder: string): string[] {
  return prefixes(folder).filter(
    (prefix) =>
      prefix === MAP_ROOT ||
      prefix === folder ||
      (branches(files, prefix) && !insideGroup(files, prefix)),
  );
}

/** The folder one step up from a folder (the root stays the root). */
export function parentFolder(files: readonly MapFile[], folder: string): string {
  const trail = crumbsOf(files, folder);
  return trail[trail.length - PARENT_STEP] ?? MAP_ROOT;
}

/** The area of a bundle of tiles. */
function restOf<Item extends MapFile | Group>(tiles: readonly Item[]): Rest {
  return {
    items: [...tiles],
    count: tiles.length,
    loc: tiles.reduce((sum, tile) => sum + tile.loc, 0),
    complexity: Math.max(...tiles.map((tile) => tile.complexity)),
  };
}

/** Whether an area is too small to stand alone in the picture. */
function tooSmall(rect: Rect, width: number, height: number): boolean {
  return rect.width < width || rect.height < height;
}

/** Lays items in a frame; the areas that are too small are bundled into one, which is laid again
 * with the rest, so that no area is drawn that nobody could read or hit. */
function layoutBundled<Item extends MapFile | Group>(
  items: readonly Item[],
  frame: Rect,
  least: { width: number; height: number },
): Placed<Item | Rest>[] {
  const sized = (list: readonly (Item | Rest)[]) => list.map((item) => ({ item, size: item.loc }));
  const first = squarify(sized(items), frame);
  const small = first.filter((entry) => tooSmall(entry.rect, least.width, least.height));
  if (small.length <= 1) {
    return first;
  }
  const kept = first.filter((entry) => !small.includes(entry)).map((entry) => entry.item);
  return squarify(sized([...kept, restOf(small.map((entry) => entry.item as Item))]), frame);
}

/** Whether an item of a bundle is a folder (else a file). */
export function isGroup(item: MapFile | Group): item is Group {
  return GROUP_FIELD in item;
}

/** The layout of a bundle on its own: every bundled area gets room, none is bundled again. */
export function layoutRest(rest: Rest, width: number, height: number): Placed<MapFile | Group>[] {
  return squarify(
    rest.items.map((item) => ({ item, size: item.loc })),
    { x: 0, y: 0, width, height },
  );
}

/** A folder with its frame and the places of its files inside; `head` is the height of its heading. */
export interface PlacedGroup {
  group: Group;
  frame: Rect;
  head: number;
  files: Placed<Tile>[];
}

/** The height of the heading of a frame: none if the frame is too small to show a name. */
function headOf(frame: Rect): number {
  return frame.width >= CODE_MAP.minGroupWidth && frame.height >= CODE_MAP.minGroupHeight
    ? CODE_MAP.groupHeader
    : 0;
}

/** The layout of the folder view: the folders side by side, inside each the files below its heading. */
export function layoutFolder(
  files: readonly MapFile[],
  folder: string,
  width: number,
  height: number,
): PlacedGroup[] {
  const groups = squarify(
    folderGroups(files, folder).map((group) => ({ item: group, size: group.loc })),
    { x: 0, y: 0, width, height },
  );
  return groups.map(({ item, rect }) => {
    const head = headOf(rect);
    const top = head > 0 ? head : CODE_MAP.groupGap;
    const inner: Rect = {
      x: rect.x + CODE_MAP.groupGap,
      y: rect.y + top,
      width: Math.max(0, rect.width - CODE_MAP.groupInset),
      height: Math.max(0, rect.height - top - CODE_MAP.groupGap),
    };
    const least = { width: CODE_MAP.minTileWidth, height: CODE_MAP.minTileHeight };
    return { group: item, frame: rect, head, files: layoutBundled(item.files, inner, least) };
  });
}

/** The layout of the overview: one area for every folder, or for the bundle of the small ones. */
export function layoutOverview(
  files: readonly MapFile[],
  width: number,
  height: number,
): Placed<Group | Rest>[] {
  const least = { width: CODE_MAP.minFolderWidth, height: CODE_MAP.minFolderHeight };
  return layoutBundled(groupsOf(files), { x: 0, y: 0, width, height }, least);
}

/** The band of the colour of a complexity: 0 is the easiest, the last is far above the limit. */
export function bandOf(complexity: number, limit: number): number {
  const found = CODE_MAP_BANDS.findIndex((share) => complexity <= share * limit);
  return found === NOT_FOUND ? CODE_MAP_BANDS.length : found;
}

/** The first of the texts that fits into `width`, else the last one cut with an ellipsis (if
 * `cut`), else nothing. A text that is a number is never cut: it is shown whole or not at all. */
export function fitText(texts: readonly string[], width: number, cut: boolean): string | null {
  const room = Math.floor((width - CODE_MAP.textPadding) / CODE_MAP.charWidth);
  const whole = texts.find((text) => text.length <= room);
  if (whole !== undefined || !cut) {
    return whole ?? null;
  }
  const last = texts[texts.length - 1] ?? "";
  return room > 1 ? `${last.slice(0, room - 1)}${NAME_CUT}` : null;
}

/** Whether an area has room for its name, and the name cut to what fits. */
export function nameFor(file: MapFile, rect: Rect): string | null {
  if (rect.width < CODE_MAP.minNameWidth || rect.height < CODE_MAP.minNameHeight) {
    return null;
  }
  const name = file.path.split(PATH_SEPARATOR).pop() ?? file.path;
  return fitText([name], rect.width, true);
}
