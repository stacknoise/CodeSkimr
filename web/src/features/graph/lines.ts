import { LEGEND_DIAGRAM } from "../../shared/legend/consts";
import { createHiddenLines } from "../../shared/legend/hiddenLines";

/** The line types of the dependency map that the legend hides (ADR 0172), for all its levels. */
export const layerLines = createHiddenLines(LEGEND_DIAGRAM.layers);

/** The strand types of the bundled edges that its legend hides (ADR 0172). */
export const bundledLines = createHiddenLines(LEGEND_DIAGRAM.bundled);
