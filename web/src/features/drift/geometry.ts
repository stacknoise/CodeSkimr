import {
  MARKER_CHOICE,
  MARKER_RULES,
  MARKER_VERSION,
  PATH,
  PLACE_DECIMALS,
  PLOT,
  ZOOM,
} from "./consts";
import type { Marker, MarkerChoice, SeriesPoint } from "./types";

/** The part of the time axis that is shown: `zoom` 1 shows all, and `offset` moves the drawing by
 * pixels to the left (a value below 0). */
export interface TimeView {
  zoom: number;
  offset: number;
}

/** The first and the last time of the series, in seconds. */
export interface Span {
  from: number;
  to: number;
}

/** The width of the plot inside the card. */
export function innerWidth(width: number): number {
  return Math.max(1, width - PLOT.left - PLOT.right);
}

/** The time span of all the points of the charts; a single point gets a span of one second. */
export function spanOf(lines: readonly (readonly SeriesPoint[])[]): Span {
  const times = lines.flatMap((points) => points.map((point) => point.at));
  const from = Math.min(...times);
  const to = Math.max(...times);
  return Number.isFinite(from) ? { from, to: Math.max(to, from + 1) } : { from: 0, to: 1 };
}

/** Keeps the view inside the drawing: not smaller than all, not pushed out of the plot. */
export function clampView(view: TimeView, width: number): TimeView {
  const zoom = Math.min(ZOOM.max, Math.max(ZOOM.min, view.zoom));
  const room = innerWidth(width) * (zoom - 1);
  return { zoom, offset: Math.min(0, Math.max(-room, view.offset)) };
}

/** Zooms by wheel notches (positive zooms out) so that the place `at` (pixels from the left edge
 * of the plot) stays where it is. */
export function zoomAt(view: TimeView, notches: number, at: number, width: number): TimeView {
  const zoom = Math.min(ZOOM.max, Math.max(ZOOM.min, view.zoom * Math.pow(ZOOM.step, -notches)));
  const ratio = zoom / view.zoom;
  return clampView({ zoom, offset: at - (at - view.offset) * ratio }, width);
}

/** The place of a time on the axis, in pixels of the drawing. */
export function xOf(at: number, span: Span, width: number, view: TimeView): number {
  const share = (at - span.from) / (span.to - span.from);
  return PLOT.left + view.offset + share * innerWidth(width) * view.zoom;
}

/** The largest value of the lines, at least 1, and the values of the ticks from 0 up to it. */
export function ticksOf(lines: readonly (readonly SeriesPoint[])[]): number[] {
  const most = Math.max(1, ...lines.flatMap((points) => points.map((point) => point.value ?? 0)));
  const step = Math.max(1, Math.ceil(most / PLOT.ticks));
  const ticks: number[] = [];
  for (let value = 0; value < most + step; value += step) {
    ticks.push(value);
  }
  return ticks;
}

/** The place of a value on the vertical axis; `top` is the value of the highest tick. */
export function yOf(value: number, top: number): number {
  const height = PLOT.height - PLOT.top - PLOT.bottom;
  return PLOT.height - PLOT.bottom - (value / Math.max(1, top)) * height;
}

function place(value: number): string {
  return value.toFixed(PLACE_DECIMALS);
}

/** The path of a line; a scan without a figure breaks it, so a gap stays a gap. */
export function pathOf(
  points: readonly SeriesPoint[],
  x: (at: number) => number,
  y: (value: number) => number,
): string {
  let path = PATH.none;
  let open = false;
  for (const point of points) {
    if (point.value === null) {
      open = false;
    } else {
      const command = open ? PATH.line : PATH.move;
      path += `${command}${place(x(point.at))}${PATH.space}${place(y(point.value))}${PATH.space}`;
      open = true;
    }
  }
  return path.trim();
}

/** The markers the user chose to see. */
export function shownMarkers(markers: readonly Marker[], choice: MarkerChoice): Marker[] {
  return markers.filter(
    (marker) =>
      choice === MARKER_CHOICE.all ||
      (choice === MARKER_CHOICE.version && marker.kind === MARKER_VERSION) ||
      (choice === MARKER_CHOICE.rules && marker.kind === MARKER_RULES),
  );
}
