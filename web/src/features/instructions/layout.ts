import { SIDE_PANEL_BOUNDS } from "../../shared/layout/consts";
import { createPaneSize } from "../../shared/layout/paneSize";
import { PANEL_PANE_KEY } from "./consts";

/** The width of the side panel for reviewing a proposal. */
export const reviewPanelWidth = createPaneSize(PANEL_PANE_KEY, SIDE_PANEL_BOUNDS);
