import { SIDE_PANEL_BOUNDS } from "../../shared/layout/consts";
import { createPaneSize } from "../../shared/layout/paneSize";
import { HITS_PANE_BOUNDS, HITS_PANE_KEY, PANEL_PANE_KEY } from "./consts";

/** The height of the hit list under the graph. */
export const hitsHeight = createPaneSize(HITS_PANE_KEY, HITS_PANE_BOUNDS);
/** The width of the side panel on the right. */
export const panelWidth = createPaneSize(PANEL_PANE_KEY, SIDE_PANEL_BOUNDS);
