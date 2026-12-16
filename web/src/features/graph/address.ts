import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import {
  ADDRESS_OFF,
  ADDRESS_ON,
  DEPTHS,
  GRAPH_ADDRESS,
  LEVEL,
  MATRIX_ADDRESS,
  MATRIX_ZOOMS,
  MATRIX_ZOOM_DEFAULT,
  VIEW_ADDRESS,
  BUNDLE_STRENGTH,
  UNIT,
  VIEW,
  VIEW_LEVEL,
  DEPTH_ALL,
  EMPTY_LIST,
} from "./consts";
import { SHOW, type Show as ShowChoice } from "./picture/consts";
import type { Level, Unit } from "./types";

/** What the address of the dependencies page holds: the question the user asked (ADR 0157). */
export interface GraphAddress {
  view: string;
  level: Level;
  unit: Unit;
  depth: number;
  /** The type in the middle of the map on the type level. */
  focus: number | null;
  /** The namespace in the middle of the map on the namespace level. */
  namespace: string | null;
}

/** Whether the query carries a part of the question of this page. */
export function hasGraphAddress(query: URLSearchParams = readQuery()): boolean {
  return Object.values(GRAPH_ADDRESS).some((name) => query.has(name));
}

function numberOf(text: string | null): number | null {
  const value = text === null ? Number.NaN : Number(text);
  return Number.isInteger(value) ? value : null;
}

/** The address as the page starts with it: a part that is missing or not known is the default. A
 * picture that does not belong to the level gives way to the map, a type level without a type to
 * the layers. */
export function readGraphAddress(query: URLSearchParams = readQuery()): GraphAddress {
  const focus = numberOf(query.get(GRAPH_ADDRESS.focus));
  const asked = Object.values(LEVEL).find((each) => each === query.get(GRAPH_ADDRESS.level));
  const level = asked === LEVEL.types && focus === null ? LEVEL.layers : (asked ?? LEVEL.layers);
  const picture = Object.values(VIEW).find((each) => each === query.get(GRAPH_ADDRESS.view));
  const wanted = picture === undefined ? null : VIEW_LEVEL[picture];
  return {
    view: picture !== undefined && (wanted === null || wanted === level) ? picture : VIEW.map,
    level,
    unit: query.get(GRAPH_ADDRESS.unit) === UNIT.files ? UNIT.files : UNIT.modules,
    depth:
      DEPTHS.find((each) => String(each.value) === query.get(GRAPH_ADDRESS.depth))?.value ??
      DEPTH_ALL,
    focus,
    namespace: query.get(GRAPH_ADDRESS.namespace),
  };
}

/** Writes the question into the address; what has its default is left out. */
export function writeGraphAddress(now: GraphAddress): void {
  writeQuery({
    [GRAPH_ADDRESS.view]: now.view === VIEW.map ? null : now.view,
    [GRAPH_ADDRESS.level]: now.level === LEVEL.layers ? null : now.level,
    [GRAPH_ADDRESS.unit]: now.unit === UNIT.modules ? null : now.unit,
    [GRAPH_ADDRESS.depth]: now.depth === DEPTH_ALL ? null : String(now.depth),
    [GRAPH_ADDRESS.focus]:
      now.level === LEVEL.types && now.focus !== null ? String(now.focus) : null,
    [GRAPH_ADDRESS.namespace]: now.level === LEVEL.namespaces ? now.namespace : null,
  });
}

/** The look of the matrix that the address holds (ADR 0157). */
export interface MatrixLook {
  grouped: boolean;
  /** `null` lets the number of modules decide. */
  folded: boolean | null;
  onlyUsed: boolean;
  zoom: number;
  query: string;
  collapsed: string[];
  focus: string | null;
}

function listOf(text: string | null): string[] {
  try {
    const parsed: unknown = JSON.parse(text ?? EMPTY_LIST);
    return Array.isArray(parsed)
      ? parsed.filter((each): each is string => typeof each === "string")
      : [];
  } catch {
    return [];
  }
}

/** The look of the matrix as the address holds it; a missing part is the default. */
export function readMatrixLook(query: URLSearchParams = readQuery()): MatrixLook {
  const fold = query.get(MATRIX_ADDRESS.fold);
  const zoom = Number(query.get(MATRIX_ADDRESS.zoom));
  return {
    grouped: query.get(MATRIX_ADDRESS.flat) !== ADDRESS_ON,
    folded: fold === null ? null : fold === ADDRESS_ON,
    onlyUsed: query.get(MATRIX_ADDRESS.onlyUsed) === ADDRESS_ON,
    zoom: MATRIX_ZOOMS.find((each) => each === zoom) ?? MATRIX_ZOOM_DEFAULT,
    query: query.get(MATRIX_ADDRESS.query) ?? "",
    collapsed: listOf(query.get(MATRIX_ADDRESS.hidden)),
    focus: query.get(MATRIX_ADDRESS.module),
  };
}

/** Writes the look of the matrix into the address; what has its default is left out. */
export function writeMatrixLook(now: MatrixLook): void {
  writeQuery({
    [MATRIX_ADDRESS.flat]: now.grouped ? null : ADDRESS_ON,
    [MATRIX_ADDRESS.fold]: now.folded === null ? null : now.folded ? ADDRESS_ON : ADDRESS_OFF,
    [MATRIX_ADDRESS.onlyUsed]: now.onlyUsed ? ADDRESS_ON : null,
    [MATRIX_ADDRESS.zoom]: now.zoom === MATRIX_ZOOM_DEFAULT ? null : String(now.zoom),
    [MATRIX_ADDRESS.query]: now.query,
    [MATRIX_ADDRESS.hidden]: now.collapsed.length === 0 ? null : JSON.stringify(now.collapsed),
    [MATRIX_ADDRESS.module]: now.focus,
  });
}

/** The look of the map that the address holds: "all connections weak" and "violations only". */
export interface MapLook {
  weak: boolean;
  violationsOnly: boolean;
}

/** The look of the map as the address holds it; a missing part is the default. */
export function readMapLook(query: URLSearchParams = readQuery()): MapLook {
  return {
    weak: query.get(VIEW_ADDRESS.weak) !== ADDRESS_OFF,
    violationsOnly: query.get(VIEW_ADDRESS.mapViolations) === ADDRESS_ON,
  };
}

/** Writes the look of the map into the address; what has its default is left out. */
export function writeMapLook(now: MapLook): void {
  writeQuery({
    [VIEW_ADDRESS.weak]: now.weak ? null : ADDRESS_OFF,
    [VIEW_ADDRESS.mapViolations]: now.violationsOnly ? ADDRESS_ON : null,
  });
}

/** The look of the bundled view: how strongly the strands are bundled, and violations only. */
export interface BundledLook {
  strength: number;
  onlyViolations: boolean;
  weak: boolean;
}

/** The look of the bundled view as the address holds it; a missing or odd part is the default. */
export function readBundledLook(query: URLSearchParams = readQuery()): BundledLook {
  const strength = Number(query.get(VIEW_ADDRESS.strength));
  const known =
    query.has(VIEW_ADDRESS.strength) &&
    strength >= BUNDLE_STRENGTH.min &&
    strength <= BUNDLE_STRENGTH.max;
  return {
    strength: known ? strength : BUNDLE_STRENGTH.initial,
    onlyViolations: query.get(VIEW_ADDRESS.bundledViolations) === ADDRESS_ON,
    weak: query.get(VIEW_ADDRESS.bundledWeak) !== ADDRESS_OFF,
  };
}

/** Writes the look of the bundled view into the address; what has its default is left out. */
export function writeBundledLook(now: BundledLook): void {
  writeQuery({
    [VIEW_ADDRESS.strength]: now.strength === BUNDLE_STRENGTH.initial ? null : String(now.strength),
    [VIEW_ADDRESS.bundledViolations]: now.onlyViolations ? ADDRESS_ON : null,
    [VIEW_ADDRESS.bundledWeak]: now.weak ? null : ADDRESS_OFF,
  });
}

/** What the picture of the layers shows: all or the violations only. */
export function readPictureShow(query: URLSearchParams = readQuery()): ShowChoice {
  return query.get(VIEW_ADDRESS.show) === SHOW.violations ? SHOW.violations : SHOW.all;
}

/** Writes what the picture shows into the address; "all" is left out. */
export function writePictureShow(show: ShowChoice): void {
  writeQuery({ [VIEW_ADDRESS.show]: show === SHOW.all ? null : show });
}

/** The parts of the address that belong to one view of the dependencies page only. */
const VIEW_PARTS: Record<string, readonly string[]> = {
  [VIEW.map]: [VIEW_ADDRESS.weak, VIEW_ADDRESS.mapViolations],
  [VIEW.matrix]: Object.values(MATRIX_ADDRESS),
  [VIEW.bundled]: [VIEW_ADDRESS.strength, VIEW_ADDRESS.bundledViolations, VIEW_ADDRESS.bundledWeak],
  [VIEW.picture]: [VIEW_ADDRESS.show],
};

/** Removes from the address the parts of every view but `shown`, so that a switch of the view does
 * not leave the look of the one before in it (issue #1522). */
export function clearOtherViewParts(shown: string): void {
  const gone = Object.entries(VIEW_PARTS)
    .filter(([view]) => view !== shown)
    .flatMap(([, parts]) => parts);
  writeQuery(Object.fromEntries(gone.map((part) => [part, null])));
}
