import { createPaneSize } from "../../shared/layout/paneSize";
import { PICKER_BOUNDS, PICKER_PANE_KEY, PREVIEW_BOUNDS, PREVIEW_PANE_KEY } from "./consts";

/** The width of the tree of namespaces; the user drags it (like the panes of the other screens). */
export const pickerWidth = createPaneSize(PICKER_PANE_KEY, PICKER_BOUNDS);
/** The width of the preview of the levels. */
export const previewWidth = createPaneSize(PREVIEW_PANE_KEY, PREVIEW_BOUNDS);
