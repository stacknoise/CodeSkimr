import { LEGEND_DIAGRAM } from "../../../shared/legend/consts";
import { createHiddenLines } from "../../../shared/legend/hiddenLines";

/** The kinds of arrow that the legend of the picture hides (ADR 0172). */
export const pictureLines = createHiddenLines(LEGEND_DIAGRAM.layerPicture);
