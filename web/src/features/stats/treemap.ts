import { CODE_MAP, CODE_MAP_BANDS, NAME_CUT, NOT_FOUND, PATH_SEPARATOR } from "./consts";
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

/** A folder group of the map with its files. */
export interface Group {
  name: string;
  loc: number;
  files: MapFile[];
}

/** The group of a file with the lines of all its files. */
export function groupsOf(files: readonly MapFile[]): Group[] {
  const byName = new Map<string, Group>();
  for (const file of files) {
    const group = byName.get(file.group) ?? { name: file.group, loc: 0, files: [] };
    group.loc += file.loc;
    group.files.push(file);
    byName.set(file.group, group);
  }
  return [...byName.values()];
}

/** A group with its frame and the places of its files inside. */
export interface PlacedGroup {
  group: Group;
  frame: Rect;
  files: Placed<MapFile>[];
}

/** The layout of the whole map: the groups side by side, inside each the files below its header. */
export function layoutMap(files: readonly MapFile[], width: number, height: number): PlacedGroup[] {
  const groups = squarify(
    groupsOf(files).map((group) => ({ item: group, size: group.loc })),
    { x: 0, y: 0, width, height },
  );
  return groups.map(({ item, rect }) => {
    const inner: Rect = {
      x: rect.x + CODE_MAP.groupGap,
      y: rect.y + CODE_MAP.groupHeader,
      width: Math.max(0, rect.width - CODE_MAP.groupInset),
      height: Math.max(0, rect.height - CODE_MAP.groupHeader - CODE_MAP.groupGap),
    };
    return {
      group: item,
      frame: rect,
      files: squarify(
        item.files.map((file) => ({ item: file, size: file.loc })),
        inner,
      ),
    };
  });
}

/** The band of the colour of a complexity: 0 is the easiest, the last is far above the limit. */
export function bandOf(complexity: number, limit: number): number {
  const found = CODE_MAP_BANDS.findIndex((share) => complexity <= share * limit);
  return found === NOT_FOUND ? CODE_MAP_BANDS.length : found;
}

/** Whether an area has room for its name, and the name cut to what fits. */
export function nameFor(file: MapFile, rect: Rect): string | null {
  if (rect.width < CODE_MAP.minNameWidth || rect.height < CODE_MAP.minNameHeight) {
    return null;
  }
  const name = file.path.split(PATH_SEPARATOR).pop() ?? file.path;
  const room = Math.floor((rect.width - CODE_MAP.textPadding) / CODE_MAP.charWidth);
  return name.length <= room ? name : `${name.slice(0, Math.max(1, room - 1))}${NAME_CUT}`;
}
