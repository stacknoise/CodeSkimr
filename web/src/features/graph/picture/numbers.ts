import { GEOMETRY as G, ON_LINE, PILL_SLIDES, TWICE } from "./consts";
import type { Point } from "./draw";
import type { PlacedArrow } from "./geometry";

/** A stretch of a line: where it starts and where it ends. */
type Stretch = [Point, Point];

const centreOf = (box: PlacedArrow): Point => ({ x: box.pillX ?? box.x, y: box.pillY });

/** Whether the point lies on the stretch. */
function onStretch([start, end]: Stretch, at: Point): boolean {
  const [dx, dy] = [end.x - start.x, end.y - start.y];
  const length = Math.hypot(dx, dy);
  if (length === 0) {
    return false;
  }
  const across = Math.abs(dx * (at.y - start.y) - dy * (at.x - start.x)) / length;
  const along = ((at.x - start.x) * dx + (at.y - start.y) * dy) / length;
  return across <= ON_LINE && along >= -ON_LINE && along <= length + ON_LINE;
}

/** The stretch of the line of an arrow on which its number stands. */
function stretchOf(box: PlacedArrow): Stretch {
  const at = centreOf(box);
  const path = box.path ?? [];
  const found = path
    .map((point, index): Stretch | null => {
      const next = path[index + 1];
      return next ? [point, next] : null;
    })
    .find((one) => one !== null && onStretch(one, at));
  if (found) {
    return found;
  }
  return [
    { x: box.x, y: box.fromY },
    { x: box.toX ?? box.x, y: box.toY },
  ];
}

/** Whether two numbers cover each other. */
function covers(a: Point, b: Point): boolean {
  return Math.abs(a.x - b.x) < G.pillWidth && Math.abs(a.y - b.y) < G.pillHeight;
}

/** The place of a number moved by `steps` sizes along its stretch, or `null` if that leaves the stretch. */
function slid(stretch: Stretch, at: Point, steps: number): Point | null {
  const [start, end] = stretch;
  const length = Math.hypot(end.x - start.x, end.y - start.y);
  const unit = { x: (end.x - start.x) / length, y: (end.y - start.y) / length };
  const size = Math.abs(unit.x) * G.pillWidth + Math.abs(unit.y) * G.pillHeight + G.pillGap;
  const moved = { x: at.x + unit.x * size * steps, y: at.y + unit.y * size * steps };
  const margin =
    Math.abs(unit.x) * (G.pillWidth / TWICE) + Math.abs(unit.y) * (G.pillHeight / TWICE);
  const along = (moved.x - start.x) * unit.x + (moved.y - start.y) * unit.y;
  return length > 0 && along >= margin && along <= length - margin ? moved : null;
}

/** Moves the numbers of the arrows along their lines until none covers another (nearest free place;
 * a number that finds none stays where it is). */
export function freeNumbers(arrows: PlacedArrow[]): PlacedArrow[] {
  const taken: Point[] = [];
  return arrows.map((box) => {
    const at = centreOf(box);
    const stretch = stretchOf(box);
    const spot = PILL_SLIDES.map((steps) => (steps === 0 ? at : slid(stretch, at, steps))).find(
      (one) => one !== null && !taken.some((other) => covers(one, other)),
    );
    const place = spot ?? at;
    taken.push(place);
    return spot ? { ...box, pillX: place.x, pillY: place.y } : box;
  });
}
