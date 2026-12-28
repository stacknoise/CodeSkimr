import { GEOMETRY as G, LINK, NO_ROW, SAMPLES, SIGN, TWICE } from "./consts";
import type { Point } from "./draw";
import { freeNumbers } from "./numbers";
import type { Arrow, Band, Cell, Chip, LooseLink, PictureModel } from "./types";

/** A thing with a place and a size, in layout units. */
export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PlacedCell extends Box {
  cell: Cell;
}

export interface PlacedChip extends Box {
  chip: Chip;
}

export interface PlacedBand extends Box {
  band: Band;
  cells: PlacedCell[];
  chips: PlacedChip[];
}

export interface PlacedArrow {
  arrow: Arrow;
  x: number;
  /** Where the line starts and where its head stands. */
  fromY: number;
  toY: number;
  /** Where the pill with the number sits. */
  pillY: number;
  /** A line that is not upright (ADR 0280: layers beside each other, the side lane): where it ends
   * and where the pill sits sideways; without them the line stands at `x`. */
  toX?: number;
  pillX?: number;
  /** A line that bends (an arrow that skips rows and runs in a lane right of the modules): the
   * corners from the start to the tip. */
  path?: Point[];
}

/** A dashed link from the column of the modules without a layer to a band, as a curve. */
export interface PlacedLoose {
  link: LooseLink;
  fromX: number;
  fromY: number;
  toX: number;
  toY: number;
}

export interface Placed {
  width: number;
  height: number;
  bands: PlacedBand[];
  arrows: PlacedArrow[];
  column: (Box & { cells: PlacedCell[] }) | null;
  links: PlacedLoose[];
}

/** How many modules fit in a row of a band of the width `width`. */
export function perRowOf(width: number): number {
  return Math.max(
    1,
    Math.floor((width - TWICE * G.bandPad + G.cellGap) / (G.cellWidth + G.cellGap)),
  );
}

/** How many modules fit in a row of a band of the full width. */
export const PER_ROW = perRowOf(G.bandWidth);

/** Where a band stands: its left edge and width (layers of one row share the width of the picture). */
interface Span {
  x: number;
  width: number;
}

function cellsOf(band: Band, top: number, span: Span): PlacedCell[] {
  const per = perRowOf(span.width);
  return band.cells.map((cell, at) => ({
    cell,
    x: span.x + G.bandPad + (at % per) * (G.cellWidth + G.cellGap),
    y: top + G.headHeight + Math.floor(at / per) * (G.cellHeight + G.cellGap),
    width: G.cellWidth,
    height: G.cellHeight,
  }));
}

function chipWidth(text: string): number {
  return text.length * G.charWidth + G.chipPad;
}

/** The chips in rows below the modules; a chip that does not fit in the row starts the next. */
function chipsOf(
  band: Band,
  top: number,
  text: (chip: Chip) => string,
  span: Span = { x: G.bandX, width: G.bandWidth },
): PlacedChip[] {
  const rows = Math.ceil(band.cells.length / perRowOf(span.width));
  const start = top + G.headHeight + rows * (G.cellHeight + G.cellGap);
  const room = span.width - TWICE * G.bandPad;
  let [x, row] = [0, 0];
  return band.chips.map((chip) => {
    const width = Math.min(room, chipWidth(text(chip)));
    if (x > 0 && x + width > room) {
      [x, row] = [0, row + 1];
    }
    const placed = {
      chip,
      x: span.x + G.bandPad + x,
      y: start + row * (G.chipHeight + G.chipGap),
      width,
      height: G.chipHeight,
    };
    x += width + G.chipGap;
    return placed;
  });
}

/** The height of a band: head, rows of modules, rows of chips, padding. */
export function bandHeight(
  band: Band,
  text: (chip: Chip) => string,
  width: number = G.bandWidth,
): number {
  const rows = Math.max(1, Math.ceil(band.cells.length / perRowOf(width)));
  const chips = chipsOf(band, 0, text, { x: G.bandX, width });
  const lastRow = chips.reduce((most, one) => Math.max(most, one.y + one.height), 0);
  const withChips =
    lastRow === 0 ? 0 : lastRow - (G.headHeight + rows * (G.cellHeight + G.cellGap)) + G.chipGap;
  return G.headHeight + rows * (G.cellHeight + G.cellGap) + withChips + G.bandPad - G.cellGap;
}

function placedBand(
  band: Band,
  [top, height]: [number, number],
  span: Span,
  text: (chip: Chip) => string,
): PlacedBand {
  return {
    band,
    x: span.x,
    y: top,
    width: span.width,
    height,
    cells: cellsOf(band, top, span),
    chips: chipsOf(band, top, text, span),
  };
}

/** The bands of the rows, top to bottom; the layers of one row stand side by side under one top and
 * with one height (ADR 0280). */
function rowBands(model: PictureModel, text: (chip: Chip) => string): PlacedBand[] {
  const rows = new Map<number, Band[]>();
  model.bands
    .filter((band) => band.side !== true)
    .forEach((band, at) => rows.set(band.row ?? at, [...(rows.get(band.row ?? at) ?? []), band]));
  let top = G.margin + G.topLane;
  return [...rows.values()].flatMap((row) => {
    const width = (G.bandWidth - (row.length - 1) * G.rowGap) / row.length;
    const height = Math.max(...row.map((band) => bandHeight(band, text, width)));
    const placed = row.map((band, at) =>
      placedBand(band, [top, height], { x: G.bandX + at * (width + G.rowGap), width }, text),
    );
    top += height + G.gapHeight;
    return placed;
  });
}

/** The bands of the side lane, one under the other in a column right of the rows. */
function sideBands(model: PictureModel, text: (chip: Chip) => string, outer: number): PlacedBand[] {
  const span = { x: G.bandX + G.bandWidth + outer + G.sideGap, width: G.sideWidth };
  let top = G.margin + G.topLane;
  return model.bands
    .filter((band) => band.side === true)
    .map((band) => {
      const height = bandHeight(band, text, span.width);
      const placed = placedBand(band, [top, height], span, text);
      top += height + G.rowGap;
      return placed;
    });
}

function bandsOf(model: PictureModel, text: (chip: Chip) => string, outer: number): PlacedBand[] {
  return [...rowBands(model, text), ...sideBands(model, text, outer)];
}

/** The x of the lanes in the free strip at the right end of the bands, from the right edge in. */
function skipLanes(): number[] {
  return Array.from(
    { length: G.skipLanes },
    (_, at) => G.bandX + G.bandWidth - G.skipEdge - at * G.skipStep,
  );
}

/** The x of the lanes between neighbouring bands: as many as fit left of the strip, so that no
 * number sits on the line of an arrow that skips a band. */
function neighbourLanes(): number[] {
  const strip = G.bandX + G.bandWidth - G.skipEdge - (G.skipLanes - 1) * G.skipStep;
  const count = Math.max(
    1,
    Math.floor((strip - G.pillWidth - G.bandX - G.laneStart) / G.laneWidth) + 1,
  );
  return Array.from({ length: count }, (_, at) => G.bandX + G.laneStart + at * G.laneWidth);
}

/** The gaps between bands (by the index of the band above) that an arrow crosses. */
function gapsOf(a: number, b: number): [number, number] {
  return [Math.min(a, b), Math.max(a, b) - 1];
}

/** The first lane that no arrow with an overlapping span uses. With more crossing arrows than lanes
 * (more than three that skip a band at once), the least used lane is shared by two. */
function freeLane(lanes: number[], taken: Map<number, [number, number][]>, span: [number, number]) {
  const busy = (x: number) =>
    (taken.get(x) ?? []).filter(([lo, hi]) => lo <= span[1] && span[0] <= hi).length;
  return lanes.reduce((best, x) => (busy(x) < busy(best) ? x : best), lanes[0] ?? G.bandX);
}

/** The index of the row of every layer by name, `-1` (no row) for the layers of the side lane. */
function rowsOf(model: PictureModel): Map<string, number> {
  const flow = model.bands.filter((band) => band.side !== true);
  const keys = flow.map((band, at) => band.row ?? at);
  const order = [...new Set(keys)];
  const rows = new Map<string, number>();
  flow.forEach((band, at) => rows.set(band.name, order.indexOf(keys[at] ?? at)));
  model.bands.filter((band) => band.side === true).forEach((band) => rows.set(band.name, NO_ROW));
  return rows;
}

/** An arrow between two bands that stand beside each other (one row, or a row and the side lane):
 * a level line between their facing edges, or a slanted one if they do not share a height. */
function sideways(arrow: Arrow, from: PlacedBand, to: PlacedBand): PlacedArrow {
  const right = to.x > from.x;
  const [x, toX] = [right ? from.x + from.width : from.x, right ? to.x : to.x + to.width];
  const [low, high] = [Math.max(from.y, to.y), Math.min(from.y + from.height, to.y + to.height)];
  const shift = (G.pillHeight / TWICE + SIGN.right) * (right ? SIGN.left : SIGN.right);
  const [fromY, toY] =
    low < high
      ? [(low + high) / TWICE + shift, (low + high) / TWICE + shift]
      : [from.y + from.height / TWICE, to.y + to.height / TWICE];
  return { arrow, x, toX, fromY, toY, pillX: (x + toX) / TWICE, pillY: (fromY + toY) / TWICE };
}

/** Whether a line between two points runs through one of the bands: tested at evenly spread
 * points along it. */
function crosses([start, end]: [Point, Point], bands: PlacedBand[]): boolean {
  return Array.from({ length: SAMPLES + 1 }, (_, at) => at / SAMPLES).some((share) => {
    const x = start.x + (end.x - start.x) * share;
    const y = start.y + (end.y - start.y) * share;
    return bands.some(
      (one) => x > one.x && x < one.x + one.width && y > one.y && y < one.y + one.height,
    );
  });
}

/** An arrow between two bands of a row that has other layers between them: up from the middle of
 * the first, level above the row, down into the middle of the second. */
function detour(arrow: Arrow, [from, to]: [PlacedBand, PlacedBand]): PlacedArrow {
  const [start, end] = [from.x + from.width / TWICE, to.x + to.width / TWICE];
  const level = Math.min(from.y, to.y) - G.detour;
  const path = [
    { x: start, y: from.y },
    { x: start, y: level },
    { x: end, y: level },
    { x: end, y: to.y },
  ];
  return {
    arrow,
    x: start,
    fromY: from.y,
    toY: to.y,
    pillX: (start + end) / TWICE,
    pillY: level,
    path,
  };
}

/** The arrow between two bands that stand beside each other: level or slanted, and over the row
 * when that would run through a third band and the way above is free. */
function beside(arrow: Arrow, bands: PlacedBand[], ends: [PlacedBand, PlacedBand]): PlacedArrow {
  const others = bands.filter((one) => !ends.includes(one));
  const direct = sideways(arrow, ...ends);
  const line: [Point, Point] = [
    { x: direct.x, y: direct.fromY },
    { x: direct.toX ?? direct.x, y: direct.toY },
  ];
  if (!crosses(line, others)) {
    return direct;
  }
  const over = detour(arrow, ends);
  const path = over.path ?? [];
  const free = path.every((point, at) => {
    const next = path[at + 1];
    return next === undefined || !crosses([point, next], others);
  });
  return free ? over : direct;
}

/** The x range in which an upright line touches both bands, or `null` if they do not overlap. */
function sharedRange(from: PlacedBand, to: PlacedBand): [number, number] | null {
  const low = Math.max(from.x, to.x) + G.headHalf;
  const high = Math.min(from.x + from.width, to.x + to.width) - G.headHalf;
  return low <= high ? [low, high] : null;
}

/** An arrow between two bands in different rows: upright at `lane` where the bands overlap, else
 * slanted from the middle of one to the middle of the other. */
function between(arrow: Arrow, [from, to]: [PlacedBand, PlacedBand], lane: number, down: boolean) {
  const range = sharedRange(from, to);
  const x = range ? Math.min(Math.max(lane, range[0]), range[1]) : from.x + from.width / TWICE;
  const fromY = down ? from.y + from.height : from.y;
  const placed: PlacedArrow = {
    arrow,
    x,
    fromY,
    toY: down ? to.y : to.y + to.height,
    pillY: fromY + (G.gapHeight / TWICE) * (down ? SIGN.right : SIGN.left),
  };
  if (range) {
    return placed;
  }
  const toX = to.x + to.width / TWICE;
  return { ...placed, toX, pillX: (x + toX) / TWICE };
}

/** The lane (its x) of every arrow between two different rows, in the order of `model.arrows`; the
 * others (beside each other, or with a layer that does not exist) have none. Each arrow gets a lane
 * of its own wherever their spans meet, so that no line runs over another and no number sits on a
 * line. */
function lanesOf(model: PictureModel, rows: Map<string, number>): (number | null)[] {
  const taken = new Map<number, [number, number][]>();
  return model.arrows.map((arrow) => {
    const [rowFrom, rowTo] = [rows.get(arrow.from), rows.get(arrow.to)];
    if (rowFrom === undefined || rowTo === undefined) {
      return null;
    }
    if (rowFrom === rowTo || rowFrom === NO_ROW || rowTo === NO_ROW) {
      return null;
    }
    const span = gapsOf(rowFrom, rowTo);
    const lane = freeLane(span[1] > span[0] ? skipLanes() : neighbourLanes(), taken, span);
    taken.set(lane, [...(taken.get(lane) ?? []), span]);
    return lane;
  });
}

/** How far right of the bands the lanes of the arrows that skip rows reach, with the room for a
 * number: 0 if none skips a row. */
function outerOf(model: PictureModel, rows: Map<string, number>, lanes: (number | null)[]): number {
  const used = model.arrows.flatMap((arrow, at) => {
    const lane = lanes[at];
    const skips = Math.abs((rows.get(arrow.to) ?? 0) - (rows.get(arrow.from) ?? 0)) > 1;
    return lane !== null && lane !== undefined && skips ? [skipLanes().indexOf(lane)] : [];
  });
  return used.length === 0
    ? 0
    : outerLane(Math.max(...used)) - (G.bandX + G.bandWidth) + G.pillWidth / TWICE;
}

/** The x of the lane in which the line of an arrow that skips rows runs, right of all bands: the
 * lane of the same index as the one the arrow leaves its layer in. */
function outerLane(at: number): number {
  return G.bandX + G.bandWidth + G.laneOut + at * G.skipStep;
}

/** An arrow that skips rows: it leaves and arrives upright at `lane` (as far as the layer reaches),
 * runs level in the gap beside each end to the lane of its index right of all bands, and down
 * that, so that it crosses no layer and no module on the way. */
function skipping(arrow: Arrow, [from, to]: [PlacedBand, PlacedBand], lane: number, down: boolean) {
  const reach = (band: PlacedBand) =>
    Math.min(Math.max(lane, band.x + G.headHalf), band.x + band.width - G.headHalf);
  const [start, end] = [reach(from), reach(to)];
  const [fromY, toY] = down ? [from.y + from.height, to.y] : [from.y, to.y + to.height];
  const sign = down ? SIGN.right : SIGN.left;
  const index = skipLanes().indexOf(lane);
  const own = (index + 1) * (G.gapHeight / (G.skipLanes + 1));
  const [leave, arrive] = [fromY + sign * own, toY - sign * own];
  const outer = outerLane(index);
  const path = [
    { x: start, y: fromY },
    { x: start, y: leave },
    { x: outer, y: leave },
    { x: outer, y: arrive },
    { x: end, y: arrive },
    { x: end, y: toY },
  ];
  return { arrow, x: start, fromY, toY, pillX: outer, pillY: (leave + arrive) / TWICE, path };
}

/** The arrows between bands. */
function arrowsOf(
  model: PictureModel,
  bands: PlacedBand[],
  rows: Map<string, number>,
  lanes: (number | null)[],
): PlacedArrow[] {
  const find = (name: string) => bands.find((one) => one.band.name === name);
  return model.arrows.flatMap((arrow, at) => {
    const [from, to] = [find(arrow.from), find(arrow.to)];
    if (!from || !to) {
      return [];
    }
    const lane = lanes[at];
    if (lane === null || lane === undefined) {
      return [beside(arrow, bands, [from, to])];
    }
    const [rowFrom, rowTo] = [rows.get(arrow.from) ?? NO_ROW, rows.get(arrow.to) ?? NO_ROW];
    const skips = Math.abs(rowTo - rowFrom) > 1;
    const placed = skips ? skipping : between;
    return [placed(arrow, [from, to], lane, rowTo > rowFrom)];
  });
}

/** The column of the modules without a layer, to the right of the bands. */
function columnOf(model: PictureModel, reach: number, left: number) {
  if (model.loose.length === 0) {
    return null;
  }
  const x = left + G.looseGap;
  const cells = model.loose.map((cell, at) => ({
    cell,
    x: x + G.bandPad,
    y: G.margin + G.headHeight + at * (G.looseCellHeight + G.cellGap),
    width: G.looseWidth - TWICE * G.bandPad,
    height: G.looseCellHeight,
  }));
  const last = cells[cells.length - 1];
  const own = last ? last.y + last.height + G.bandPad : 0;
  return { x, y: G.margin, width: G.looseWidth, height: Math.max(own, reach) - G.margin, cells };
}

function linksOf(model: PictureModel, bands: PlacedBand[], cells: PlacedCell[]): PlacedLoose[] {
  return model.looseLinks.flatMap((link) => {
    const band = bands.find((one) => one.band.name === link.layer);
    const cell = cells.find((one) => one.cell.name === link.module);
    if (!band || !cell) {
      return [];
    }
    const [start, end] = [
      { x: cell.x, y: cell.y + cell.height / TWICE },
      { x: band.x + band.width, y: band.y + band.height / TWICE },
    ];
    const [a, b] = link.direction === LINK.uses ? [start, end] : [end, start];
    return [{ link, fromX: a.x, fromY: a.y, toX: b.x, toY: b.y }];
  });
}

/** Gives every part of the picture its place. */
export function place(model: PictureModel, text: (chip: Chip) => string): Placed {
  const rows = rowsOf(model);
  const lanes = lanesOf(model, rows);
  const outer = outerOf(model, rows, lanes);
  const bands = bandsOf(model, text, outer);
  const reach = bands.length
    ? Math.max(...bands.map((one) => one.y + one.height)) + G.margin
    : G.margin * TWICE;
  const reachRight = Math.max(
    ...bands.map((one) => one.x + one.width),
    G.bandX + G.bandWidth + outer,
  );
  const column = columnOf(model, reach, reachRight);
  const right = column ? column.x + column.width : reachRight;
  return {
    width: right + G.margin,
    height: Math.max(reach, column ? column.y + column.height + G.margin : 0),
    bands,
    arrows: freeNumbers(arrowsOf(model, bands, rows, lanes)),
    column,
    links: linksOf(model, bands, column?.cells ?? []),
  };
}
