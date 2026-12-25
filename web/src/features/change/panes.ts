import { createPaneSize } from "../../shared/layout/paneSize";
import {
  IMPACT_PANE_BOUNDS,
  IMPACT_PANE_KEY,
  METRICS_PANE_BOUNDS,
  METRICS_PANE_KEY,
  REVIEW_PANE_BOUNDS,
  REVIEW_PANE_KEY,
} from "./consts";

/** The width of the table of the symbols in the view "Impact". */
export const impactWidth = createPaneSize(IMPACT_PANE_KEY, IMPACT_PANE_BOUNDS);
/** The width of the list "Worse" in the view "Metrics". */
export const metricsWidth = createPaneSize(METRICS_PANE_KEY, METRICS_PANE_BOUNDS);
/** The width of the queue in the working mode of the view "Review". */
export const reviewQueueWidth = createPaneSize(REVIEW_PANE_KEY, REVIEW_PANE_BOUNDS);
