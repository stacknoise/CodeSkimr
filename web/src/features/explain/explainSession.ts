import { afterEach } from "vitest";
import { useServerSession } from "../../tests/commands";
import { VIEW, PART } from "./consts";
import { chooseView, clearExplanation, setChoosingView, showPart } from "./explain";

/** A signed-in session for a test of the tab "Explanation": every test ends with the source part,
 * the dialog closed and the flow diagram as the view. */
export function useExplainSession(): void {
  useServerSession();
  afterEach(() => {
    showPart(PART.source);
    setChoosingView(false);
    chooseView(VIEW.flow);
    clearExplanation();
  });
}
