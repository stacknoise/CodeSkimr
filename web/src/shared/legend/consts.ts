/** Prefix of the `sessionStorage` key under which a diagram keeps its hidden line types (ADR 0172). */
export const HIDDEN_LINES_PREFIX = "codeskimr.legend.hidden.";

/** The diagrams that keep their hidden line types, one key each. */
export const LEGEND_DIAGRAM = {
  layers: "layers",
  usages: "usages",
  layerPicture: "layer-picture",
  bundled: "bundled",
} as const;
export type LegendDiagram = (typeof LEGEND_DIAGRAM)[keyof typeof LEGEND_DIAGRAM];

/** Separator of the line types in the stored text. */
export const KIND_SEPARATOR = ",";
