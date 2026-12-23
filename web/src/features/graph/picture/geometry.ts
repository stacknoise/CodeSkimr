import { GEOMETRY as G, LINK, NO_ROW, SIGN, TWICE } from "./consts";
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
  let top = G.margin;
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
function sideBands(model: PictureModel, text: (chip: Chip) => string): PlacedBand[] {
  const span = { x: G.bandX + G.bandWidth + G.sideGap, width: G.sideWidth };
  let top = G.margin;
  return model.bands
    .filter((band) => band.side === true)
    .map((band) => {
      const height = bandHeight(band, text, span.width);
      const placed = placedBand(band, [top, height], span, text);
      top += height + G.rowGap;
      return placed;
    });
}

function bandsOf(model: PictureModel, text: (chip: Chip) => string): PlacedBand[] {
  return [...rowBands(model, text), ...sideBands(model, text)];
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

/** The row of every band by its top, `-1` for the side lane. */
function rowIndexOf(bands: PlacedBand[]): (band: PlacedBand) => number {
  const tops = [...new Set(bands.filter((one) => one.band.side !== true).map((one) => one.y))];
  return (band) => (band.band.side === true ? NO_ROW : tops.indexOf(band.y));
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

/** The arrows between bands, each in a lane of its own wherever their spans meet, so that no line
 * runs over another and no number sits on a line. */
function arrowsOf(model: PictureModel, bands: PlacedBand[]): PlacedArrow[] {
  const find = (name: string) => bands.find((one) => one.band.name === name);
  const rowOf = rowIndexOf(bands);
  const taken = new Map<number, [number, number][]>();
  return model.arrows.flatMap((arrow) => {
    const [from, to] = [find(arrow.from), find(arrow.to)];
    if (!from || !to) {
      return [];
    }
    const [rowFrom, rowTo] = [rowOf(from), rowOf(to)];
    if (rowFrom === rowTo || rowFrom === NO_ROW || rowTo === NO_ROW) {
      return [sideways(arrow, from, to)];
    }
    const span = gapsOf(rowFrom, rowTo);
    const lane = freeLane(span[1] > span[0] ? skipLanes() : neighbourLanes(), taken, span);
    taken.set(lane, [...(taken.get(lane) ?? []), span]);
    return [between(arrow, [from, to], lane, rowTo > rowFrom)];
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
  const bands = bandsOf(model, text);
  const reach = bands.length
    ? Math.max(...bands.map((one) => one.y + one.height)) + G.margin
    : G.margin * TWICE;
  const reachRight = Math.max(...bands.map((one) => one.x + one.width), G.bandX + G.bandWidth);
  const column = columnOf(model, reach, reachRight);
  const right = column ? column.x + column.width : reachRight;
  return {
    width: right + G.margin,
    height: Math.max(reach, column ? column.y + column.height + G.margin : 0),
    bands,
    arrows: arrowsOf(model, bands),
    column,
    links: linksOf(model, bands, column?.cells ?? []),
  };
}
