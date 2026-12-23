/** A layer as `layers.get` and `layers.set` carry it (crates/app/src/ui_commands/layers.rs). */
export interface LayerEntry {
  name: string;
  namespaces: string[];
  /** Only a suggestion fills this: the layers this one may use (ADR 0145). `layers.get` never
   * sends it; `layers.set` takes it as given. */
  may_use?: string[];
  /** Where the layer stands in the pictures (ADR 0280): the number of its row, `"side"` for the
   * side lane, `null` or missing for a row of its own at its place in the list. */
  level?: LayerLevel | null;
}

/** The place of a layer in the pictures: a row number or the side lane. */
export type LayerLevel = number | "side";

/** A layer of the answer of `layers.suggest` (crates/application/src/layer_suggest.rs). */
export interface SuggestedLayer {
  name: string;
  namespaces: string[];
  may_use: string[];
  /** References that start in this layer and point to a higher one. */
  back_references: number;
}

/** The answer of `layers.suggest`. */
export interface Suggestion {
  snapshot: number | null;
  layers: SuggestedLayer[];
  references: number;
  /** Namespaces that no dependency touches; they get no layer. */
  unplaced: string[];
  /** Namespaces that went into the layer of the namespace above them. */
  followed_parent: string[];
  /** The proposed layers as the text of the `[[layers]]` tables. */
  toml: string;
}

/** A namespace of the newest scan and the layer that owns it now. */
export interface NamespaceEntry {
  name: string;
  types: number;
  layer: string | null;
}

/** The answer of `layers.get`. */
export interface LayersData {
  scanned: boolean;
  layers: LayerEntry[];
  namespaces: NamespaceEntry[];
  /** The version of the project file as it was read; sent back with a change (CFG-106). */
  file_version: string;
}

/** One row of the namespace tree: a prefix of the names and everything below it. */
export interface PrefixNode {
  prefix: string;
  label: string;
  depth: number;
  /** Types in the namespaces at or below the prefix. */
  types: number;
  children: PrefixNode[];
}
