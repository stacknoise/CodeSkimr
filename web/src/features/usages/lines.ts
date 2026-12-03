import { LEGEND_DIAGRAM } from "../../shared/legend/consts";
import { createHiddenLines } from "../../shared/legend/hiddenLines";

/** The line types of the usage graph that its legend hides (ADR 0172). */
export const usageLines = createHiddenLines(LEGEND_DIAGRAM.usages);
