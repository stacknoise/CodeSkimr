import { GEOMETRY as G, LINK, SIGN, TWICE } from "./consts";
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

/** How many modules fit in a row of a band. */
export const PER_ROW = Math.floor(
  (G.bandWidth - TWICE * G.bandPad + G.cellGap) / (G.cellWidth + G.cellGap),
);

function cellsOf(band: Band, top: number): PlacedCell[] {
  return band.cells.map((cell, at) => ({
    cell,
    x: G.bandX + G.bandPad + (at % PER_ROW) * (G.cellWidth + G.cellGap),
    y: top + G.headHeight + Math.floor(at / PER_ROW) * (G.cellHeight + G.cellGap),
    width: G.cellWidth,
    height: G.cellHeight,
  }));
}

function chipWidth(text: string): number {
  return text.length * G.charWidth + G.chipPad;
}

/** The chips in rows below the modules; a chip that does not fit in the row starts the next. */
function chipsOf(band: Band, top: number, text: (chip: Chip) => string): PlacedChip[] {
  const rows = Math.ceil(band.cells.length / PER_ROW);
  const start = top + G.headHeight + rows * (G.cellHeight + G.cellGap);
  const room = G.bandWidth - TWICE * G.bandPad;
  let [x, row] = [0, 0];
  return band.chips.map((chip) => {
    const width = Math.min(room, chipWidth(text(chip)));
    if (x > 0 && x + width > room) {
      [x, row] = [0, row + 1];
    }
    const placed = {
      chip,
      x: G.bandX + G.bandPad + x,
      y: start + row * (G.chipHeight + G.chipGap),
      width,
      height: G.chipHeight,
    };
    x += width + G.chipGap;
    return placed;
  });
}

/** The height of a band: head, rows of modules, rows of chips, padding. */
export function bandHeight(band: Band, text: (chip: Chip) => string): number {
  const rows = Math.max(1, Math.ceil(band.cells.length / PER_ROW));
  const chips = chipsOf(band, 0, text);
  const lastRow = chips.reduce((most, one) => Math.max(most, one.y + one.height), 0);
  const withChips =
    lastRow === 0 ? 0 : lastRow - (G.headHeight + rows * (G.cellHeight + G.cellGap)) + G.chipGap;
  return G.headHeight + rows * (G.cellHeight + G.cellGap) + withChips + G.bandPad - G.cellGap;
}

function bandsOf(model: PictureModel, text: (chip: Chip) => string): PlacedBand[] {
  let top = G.margin;
  return model.bands.map((band) => {
    const height = bandHeight(band, text);
    const placed: PlacedBand = {
      band,
      x: G.bandX,
      y: top,
      width: G.bandWidth,
      height,
      cells: cellsOf(band, top),
      chips: chipsOf(band, top, text),
    };
    top += height + G.gapHeight;
    return placed;
  });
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

/** The arrows between bands, each in a lane of its own wherever their spans meet, so that no line
 * runs over another and no number sits on a line. */
function arrowsOf(model: PictureModel, bands: PlacedBand[]): PlacedArrow[] {
  const at = (name: string) => bands.findIndex((one) => one.band.name === name);
  const taken = new Map<number, [number, number][]>();
  return model.arrows.flatMap((arrow) => {
    const [from, to] = [bands[at(arrow.from)], bands[at(arrow.to)]];
    if (!from || !to) {
      return [];
    }
    const down = at(arrow.to) > at(arrow.from);
    const span = gapsOf(at(arrow.from), at(arrow.to));
    const x = freeLane(span[1] > span[0] ? skipLanes() : neighbourLanes(), taken, span);
    taken.set(x, [...(taken.get(x) ?? []), span]);
    const fromY = down ? from.y + from.height : from.y;
    return [
      {
        arrow,
        x,
        fromY,
        toY: down ? to.y : to.y + to.height,
        pillY: fromY + (G.gapHeight / TWICE) * (down ? SIGN.right : SIGN.left),
      },
    ];
  });
}

/** The column of the modules without a layer, to the right of the bands. */
function columnOf(model: PictureModel, reach: number) {
  if (model.loose.length === 0) {
    return null;
  }
  const x = G.bandX + G.bandWidth + G.looseGap;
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
  const last = bands[bands.length - 1];
  const reach = last ? last.y + last.height + G.margin : G.margin * TWICE;
  const column = columnOf(model, reach);
  const right = column ? column.x + column.width : G.bandX + G.bandWidth;
  return {
    width: right + G.margin,
    height: Math.max(reach, column ? column.y + column.height + G.margin : 0),
    bands,
    arrows: arrowsOf(model, bands),
    column,
    links: linksOf(model, bands, column?.cells ?? []),
  };
}
