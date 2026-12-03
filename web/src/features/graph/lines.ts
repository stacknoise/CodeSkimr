import { LEGEND_DIAGRAM } from "../../shared/legend/consts";
import { createHiddenLines } from "../../shared/legend/hiddenLines";

/** The line types of the dependency map that the legend hides (ADR 0172), for all its levels. */
export const layerLines = createHiddenLines(LEGEND_DIAGRAM.layers);
