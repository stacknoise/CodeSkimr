import { cleanup, fireEvent, screen, waitFor, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { openDisplay } from "../../tests/display";
import { startPage, usePage } from "../../tests/modules-answer";
import { BUNDLED_VIEW_NAME, LEVEL, VIEW } from "./consts";
import { resetGraph, setGraphLevel, setGraphView } from "./graph";

usePage(VIEW.bundled);

/** The page as the browser shows it after "back": nothing in memory, only the entry of the history. */
function leaveAndComeBack(): void {
  cleanup();
  resetGraph();
  setGraphLevel(LEVEL.layers);
  setGraphView(VIEW.map);
}

describe("going back to the bundled view (ADR 0157)", () => {
  it("brings back the chosen module and the switch for violations", async () => {
    window.history.replaceState(null, "", "/graph");
    startPage();
    const panel = await screen.findByRole("complementary", { name: "Module" });
    fireEvent.click(within(panel).getByRole("button", { name: "Db" }));
    await openDisplay();
    fireEvent.click(screen.getByRole("switch", { name: "Only violations" }));
    await waitFor(() =>
      expect(window.history.state?.views?.[BUNDLED_VIEW_NAME]?.data.chosen).toBe("Db"),
    );
    expect(window.location.search).toContain("bundle_violations=1");

    leaveAndComeBack();
    startPage();

    const back = await screen.findByRole("complementary", { name: "Module" });
    expect(within(back).getByRole("button", { name: "Db" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await openDisplay();
    expect(screen.getByRole("switch", { name: "Only violations" })).toBeChecked();
  });
});
