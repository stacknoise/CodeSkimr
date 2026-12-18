import { exportExplanationsOf, onExportPage } from "../../shared/ui/exportPage";

/** Whether the tab "Explanation" is offered for a symbol: always in the app; in an export only when
 * the file holds an explanation text of the symbol (the export has no source and no AI connection). */
export function explainOffered(symbol: number): boolean {
  return !onExportPage() || exportExplanationsOf(symbol).length > 0;
}

/** Whether the sequence of the calls is offered: it is drawn from the stored calls, which an export
 * does not hold. */
export function sequenceOffered(): boolean {
  return !onExportPage();
}

/** Whether the tab "AI code review" is offered: it needs the server and the AI, which an export has
 * neither of (ADR 0257). */
export function reviewOffered(): boolean {
  return !onExportPage();
}
