import type { ChipKind, LINK, RULE_KIND } from "./consts";
import type { LevelRows } from "../../layers/draft";
import type { ModuleCycle, ModuleEdge, ModulesData } from "../types";
import type { RuleOut, ViolationOut } from "../../rules/types";

/** What the picture reads: the answers of `graph.modules` and `rules.show` (the layers come with
 * the order of the bands). */
export interface PictureInput {
  layers: string[];
  /** The rows of layers, outer first, and the side lane (ADR 0280); absent = every layer is a row of its own. */
  levelRows?: LevelRows;
  /** The namespaces each layer owns, for a prefix of a rule that no module shows. */
  owned: Record<string, string[]>;
  modules: ModulesData;
  rules: { rules: RuleOut[] } | null;
}

/** A module as a small box in a band, or in the column of the modules without a layer. */
export interface Cell {
  name: string;
  files: number;
  uses: number;
  usedBy: number;
  inCycle: boolean;
}

/** A line inside a band: a cycle between two of its modules or a rule that is broken in it. */
export interface Chip {
  id: string;
  kind: ChipKind;
  /** The two ends of the cycle or the rule. */
  from: string;
  to: string;
  /** Rückgriffe of a cycle, places of a rule. */
  count: number;
  /** The group of violations that a press selects; `null` for a cycle. */
  group: string | null;
}

/** One band: a layer with its modules and its chips. */
export interface Band {
  name: string;
  /** The layers it may use; `null` if it is not limited. */
  mayUse: string[] | null;
  cells: Cell[];
  chips: Chip[];
  /** The row of the band (ADR 0280): bands with the same number stand side by side; absent = a row of its own. */
  row?: number;
  /** In the side lane, a column right of all rows. */
  side?: boolean;
}

/** The violations that one arrow or one chip stands for. */
export interface Group {
  id: string;
  /** `layers`: the layer rule; `forbid`: one `forbid` rule; `edges`: only the dependency map knows. */
  rule: (typeof RULE_KIND)[keyof typeof RULE_KIND];
  /** What the rule says, `forbid` rules: its own text. */
  forbid: RuleOut | null;
  from: string;
  to: string;
  violations: ViolationOut[];
  edges: ModuleEdge[];
  /** How many places the violations have. */
  places: number;
}

/** An arrow between two layers. */
export interface Arrow {
  id: string;
  from: string;
  to: string;
  count: number;
  violation: boolean;
  /** The group of violations of a violation arrow; `null` for an allowed one. */
  group: string | null;
}

/** A dashed arrow between a module without a layer and a layer. */
export interface LooseLink {
  module: string;
  layer: string;
  /** `uses`: the module uses the layer; `usedBy`: the layer uses the module. */
  direction: (typeof LINK)[keyof typeof LINK];
  count: number;
}

/** Everything the picture shows, before it has places. */
export interface PictureModel {
  bands: Band[];
  loose: Cell[];
  looseLinks: LooseLink[];
  arrows: Arrow[];
  groups: Group[];
  cycles: ModuleCycle[];
  /** Modules the report leaves out (`graph.max_modules`). */
  left: number;
}
