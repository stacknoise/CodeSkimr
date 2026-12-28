/** One placed layer, in layout units (`BoxOut` in crates/app/src/ui_commands/graph.rs). */
export interface LayerBox {
  /** The key of the box in the links and the selection. */
  name: string;
  /** The text of the box: the short name; the path is in `context`. */
  label: string;
  /** The namespaces in front of a type, as a breadcrumb; empty where there is none. */
  context: string;
  x: number;
  y: number;
  width: number;
  height: number;
  rank: number;
  order: number;
  /** Name of the layer that owns the box; for a layer box its own name. */
  layer: string | null;
  /** Number of types in a namespace box; `null` on the layer level. */
  types: number | null;
  /** Id of the type of a box on the type level; `null` on the other levels. */
  symbol: number | null;
}

/** The stripe of one layer behind the rows of its boxes (`BandOut`). */
export interface LayerBand {
  name: string;
  rank: number;
  y: number;
  height: number;
  /** In the side lane (ADR 0280): the stripe is the column `x` to `x + width` beside the rows. A row stripe with a `width` ends before the lane. */
  lane?: boolean;
  x?: number;
  width?: number;
}

/** What a box stands for. */
export type Level = "layers" | "namespaces" | "types" | "modules";

/** One dependency between two layers. */
export interface LayerLink {
  from: string;
  to: string;
  count: number;
  violates_layering: boolean;
  in_cycle: boolean;
}

/** The type in the middle of the map on the type level, and what the picture leaves out. */
export interface FocusInfo {
  /** Id of the type in the middle; `null` for a namespace. */
  symbol: number | null;
  name: string;
  users_more: number;
  used_more: number;
}

/** The imports of a package of the workspace that name no symbol of it (`UnresolvedOut`). */
export interface UnresolvedUses {
  package: string;
  /** The layer that holds the package; `null` if none does. */
  layer: string | null;
  places: number;
}

/** A dependency between two layers that only probable references show (`ProbableOut`, mock 68 A). */
export interface ProbableLink {
  from: string;
  to: string;
  /** How many places refer into the layer. */
  places: number;
}

/** The answer of `graph.layers`. */
export interface GraphData {
  snapshot: number | null;
  width: number;
  height: number;
  boxes: LayerBox[];
  bands: LayerBand[];
  links: LayerLink[];
  /** The type in the middle; `null` on the other levels. */
  focus: FocusInfo | null;
  /** The packages whose imports name no symbol, on the layer level; empty elsewhere. */
  unresolved: UnresolvedUses[];
  /** The dependencies that only probable references show, on the layer level; missing in answers of an older server. */
  probable?: ProbableLink[];
}

/** Zoom and shift of the picture: a point of the layout appears at `x + scale * point`. */
export interface View {
  scale: number;
  x: number;
  y: number;
}

/** A width and a height. */
export interface Size {
  width: number;
  height: number;
}

/** One row of the table of modules (`ModuleRow` in crates/app/src/ui_commands/graph_modules.rs). */
export interface ModuleRow {
  name: string;
  layer: string | null;
  incoming: number;
  outgoing: number;
  /** Stability in thousandths, `null` for a module without any dependency. */
  stability: number | null;
  types: number;
  /** Number of files that hold those types. */
  files: number;
  in_cycle: boolean;
  violations: number;
  /** The row is a file, its name a path: only `/` cuts it, the dot of the extension does not. */
  is_file?: boolean;
}

/** A dependency between two modules. */
export interface ModuleEdge {
  from: string;
  to: string;
  count: number;
}

/** A ring of modules and the edges that end it. */
export interface ModuleCycle {
  modules: string[];
  edges: ModuleEdge[];
  resolution: ModuleEdge[];
}

/** A ring that only exists over references the resolver is not sure about (issue 1856); `unsure`
 * are the dependencies of the ring that no certain reference shows. */
export interface PossibleCycle {
  modules: string[];
  edges: ModuleEdge[];
  unsure: ModuleEdge[];
}

/** A dependency between two modules that breaks the layering. */
export interface ModuleViolation {
  edge: ModuleEdge;
  from_layer: string;
  to_layer: string;
}

/** A module that stands out. */
export interface ModuleRisk {
  module: string;
  incoming: number;
  stability: number;
  depends_on: string;
  depends_on_stability: number;
}

/** One place where something in a module refers to something in another. */
export interface ModulePlace {
  path: string;
  /** Counted from 1. */
  line: number;
  from: string;
  to: string;
}

/** The answer of `graph.module_places`: the places of one dependency, cut to a limit. */
export interface PlacesData {
  snapshot: number | null;
  /** How many places the dependency has, also those that were cut. */
  total: number;
  places: ModulePlace[];
}

/** What the tab "Modules" shows beside the picture. */
export interface ModulesInfo {
  modules: ModuleRow[];
  modules_more: number;
  cycles: ModuleCycle[];
  violations: ModuleViolation[];
  risks: ModuleRisk[];
}

/** What the rows of the matrix and the bundled view stand for: modules or files. */
export type Unit = "modules" | "files";

/** One file of the answer of `graph.files` (`FileRow` in crates/application/src/file_report.rs). */
export interface FileRow {
  path: string;
  module: string | null;
  layer: string | null;
  incoming: number;
  outgoing: number;
  in_cycle: boolean;
  violations: number;
}

/** The answer of `graph.files`: the most referenced files and the dependencies between them. */
export interface FilesData {
  snapshot: number | null;
  files: FileRow[];
  links: LayerLink[];
  files_more: number;
  cycles: number;
}

/** The answer of `graph.modules`: the picture as of `graph.layers`, and the numbers. */
export type ModulesData = GraphData & ModulesInfo;
