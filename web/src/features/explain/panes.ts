import { createPaneSize } from "../../shared/layout/paneSize";
import { EXPLAIN_PANE_BOUNDS, EXPLAIN_PANE_KEY } from "./consts";

/** The width of the column "Source" in the explanation. */
export const explainWidth = createPaneSize(EXPLAIN_PANE_KEY, EXPLAIN_PANE_BOUNDS);
