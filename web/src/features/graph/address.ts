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
  UNIT,
  VIEW,
  DEPTH_ALL,
} from "./consts";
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

/** The level each picture draws; the map draws every level. */
const VIEW_LEVEL: Record<string, Level | null> = {
  [VIEW.map]: null,
  [VIEW.matrix]: LEVEL.modules,
  [VIEW.bundled]: LEVEL.modules,
  [VIEW.picture]: LEVEL.layers,
};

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
    const parsed: unknown = JSON.parse(text ?? "[]");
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
