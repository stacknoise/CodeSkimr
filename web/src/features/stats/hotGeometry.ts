import { HOT_CHART, HOT_LABELS, HOT_SERIES, PATH_SEPARATOR, POINT_SEPARATOR } from "./consts";
import type { HotFile, SeriesPoint } from "./types";

/** The scales of the picture: the largest value of each axis and the functions from a value to a
 * place. */
export interface HotScale {
  maxX: number;
  maxY: number;
  x: (changes: number) => number;
  y: (complexity: number) => number;
}

/** Scales the axes so that the files and the limits of the red field all fit, with some room. */
export function hotScale(files: readonly HotFile[], limits: [number, number]): HotScale {
  const [changeLimit, complexityLimit] = limits;
  const most = (pick: (file: HotFile) => number, limit: number) =>
    Math.ceil(Math.max(limit, ...files.map(pick)) * HOT_CHART.headroom);
  const maxX = most((file) => file.changes, changeLimit);
  const maxY = most((file) => file.complexity, complexityLimit);
  const pad = HOT_CHART.plotPad;
  const width = HOT_CHART.width - HOT_CHART.left - HOT_CHART.right - HOT_CHART.padSides * pad;
  const height = HOT_CHART.height - HOT_CHART.top - HOT_CHART.bottom - HOT_CHART.padSides * pad;
  return {
    maxX,
    maxY,
    x: (changes) => HOT_CHART.left + pad + (changes / maxX) * width,
    y: (complexity) => HOT_CHART.height - HOT_CHART.bottom - pad - (complexity / maxY) * height,
  };
}

/** The values of an axis from 0 up to its end, in a few equal steps. */
export function hotTicks(max: number): number[] {
  const step = Math.max(1, Math.ceil(max / HOT_CHART.ticks));
  const ticks: number[] = [];
  for (let value = 0; value <= max; value += step) {
    ticks.push(value);
  }
  return ticks;
}

/** One bubble: the place of a file and the radius that grows with its lines. */
export interface Bubble {
  file: HotFile;
  x: number;
  y: number;
  radius: number;
  /** Whether the picture writes the name of the file next to it. */
  named: boolean;
}

/** The offsets from the column to try, from the middle outwards: 0, +d, -d, +2d, -2d, ... */
function swarmOffsets(reach: number): number[] {
  const step = reach / HOT_CHART.swarmSteps;
  const sides = Array.from({ length: HOT_CHART.swarmSteps }, (_, index) => (index + 1) * step);
  return [0, ...sides.flatMap((offset) => [offset, -offset])];
}

/** How deep a bubble at a place cuts into the bubbles that are already placed. */
function overlap(x: number, spot: Bubble, placed: readonly Bubble[]): number {
  return placed.reduce((sum, other) => {
    const gap = Math.hypot(x - other.x, spot.y - other.y);
    return sum + Math.max(0, spot.radius + other.radius + HOT_CHART.swarmGap - gap);
  }, 0);
}

/** Moves a bubble sideways, inside its column, to the first place where it touches no other one;
 * if there is none, to the place where it cuts in least. */
function pushApart(bubble: Bubble, placed: readonly Bubble[], reach: number): Bubble {
  const x = swarmOffsets(reach)
    .map((offset) => bubble.x + offset)
    .reduce((best, candidate) =>
      overlap(candidate, bubble, placed) < overlap(best, bubble, placed) ? candidate : best,
    );
  return { ...bubble, x };
}

/** Places the files. The radius goes with the square root of the lines, so that the area is the
 * size. The changes are whole numbers, so many files share a column: the bubbles that would cover
 * each other are moved sideways inside the column (the big ones keep the middle), so that each
 * one stays visible and can be clicked. The exact numbers stay in the tooltip and the table. */
export function bubbles(files: readonly HotFile[], scale: HotScale): Bubble[] {
  const biggest = Math.max(1, ...files.map((file) => file.loc));
  const span = HOT_CHART.radiusMax - HOT_CHART.radiusMin;
  const reach = (scale.x(1) - scale.x(0)) * HOT_CHART.swarmReach;
  const spots = files.map((file) => ({
    file,
    x: scale.x(file.changes),
    y: scale.y(file.complexity),
    radius: HOT_CHART.radiusMin + Math.sqrt(file.loc / biggest) * span,
    named: file.hot && file.rank <= HOT_LABELS,
  }));
  const placed: Bubble[] = [];
  [...spots]
    .sort((a, b) => b.radius - a.radius)
    .forEach((spot) => placed.push(pushApart(spot, placed, reach)));
  return spots.map((spot) => placed.find((one) => one.file === spot.file) ?? spot);
}

/** The last part of a path, which a label has room for. */
export function baseName(path: string): string {
  return path.split(PATH_SEPARATOR).pop() ?? path;
}

/** One scan of a series, placed in the chart; a scan before the file was first seen has no `y`. */
export interface SeriesDot {
  point: SeriesPoint;
  x: number;
  y: number | null;
}

/** The scale of the series: the highest value, which the y axis ends with. */
export function seriesTop(points: readonly SeriesPoint[]): number {
  return Math.max(1, ...points.map((point) => point.complexity ?? 0));
}

/** The y place of a complexity in the chart of a series. */
export function seriesY(value: number, top: number): number {
  const height = HOT_SERIES.height - HOT_SERIES.top - HOT_SERIES.bottom;
  return HOT_SERIES.height - HOT_SERIES.bottom - (value / top) * height;
}

/** Places the scans from left to right at equal distances. */
export function seriesDots(points: readonly SeriesPoint[]): SeriesDot[] {
  const top = seriesTop(points);
  const width = HOT_SERIES.width - HOT_SERIES.left - HOT_SERIES.right;
  const last = Math.max(1, points.length - 1);
  return points.map((point, index) => ({
    point,
    x: HOT_SERIES.left + (index / last) * width,
    y: point.complexity === null ? null : seriesY(point.complexity, top),
  }));
}

/** The line of the complexity over the scans of a series, as the points of a polyline; a scan
 * before the file was first seen has none. */
export function seriesPoints(points: readonly SeriesPoint[]): string {
  return seriesDots(points)
    .flatMap((dot) => (dot.y === null ? [] : [`${dot.x},${dot.y}`]))
    .join(POINT_SEPARATOR);
}

/** The places of the scans in which the file changed, along the line of the series. */
export function changeMarks(points: readonly SeriesPoint[]): number[] {
  return seriesDots(points).flatMap((dot) => (dot.point.changed ? [dot.x] : []));
}
