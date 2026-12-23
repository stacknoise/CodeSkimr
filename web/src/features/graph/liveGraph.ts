import { diffMarks, type Mark } from "../../shared/live/changes";
import { MARK } from "../../shared/live/consts";
import { BOX_PART, KEY_JOIN, LINK_PART } from "./consts";
import type { GraphData, LayerBox, LayerLink } from "./types";

/** The key of a box in the marks: boxes keep their name from scan to scan, their place does not. */
export const boxKey = (name: string): string => [BOX_PART, name].join(KEY_JOIN);
/** The key of a link in the marks. */
export const linkKey = (link: { from: string; to: string }): string =>
  [LINK_PART, link.from, link.to].join(KEY_JOIN);

const sameBox = (a: LayerBox, b: LayerBox): boolean => a.types === b.types && a.layer === b.layer;
const sameLink = (a: LayerLink, b: LayerLink): boolean =>
  a.count === b.count && a.violates_layering === b.violates_layering && a.in_cycle === b.in_cycle;

/** What a scan did to a map: boxes and links that are new, or whose figures changed. What left is
 * not marked, the map has just stopped drawing it (ADR 0275). */
export function graphMarks(before: GraphData, after: GraphData): Map<string, Mark> {
  const marks = new Map<string, Mark>();
  const parts = [
    diffMarks(before.boxes, after.boxes, (box) => boxKey(box.name), sameBox),
    diffMarks(before.links, after.links, linkKey, sameLink),
  ];
  for (const part of parts) {
    for (const [key, mark] of part) {
      if (mark !== MARK.removed) {
        marks.set(key, mark);
      }
    }
  }
  return marks;
}

/** The new map with the old box objects where a box did not change at all, so that the page keeps
 * the buttons it has (focus stays) and draws them again only where something changed. */
export function reuseGraph(before: GraphData, after: GraphData): GraphData {
  const boxes = new Map(before.boxes.map((box) => [box.name, box] as const));
  return {
    ...after,
    boxes: after.boxes.map((box) => {
      const old = boxes.get(box.name);
      return old !== undefined && JSON.stringify(old) === JSON.stringify(box) ? old : box;
    }),
  };
}
