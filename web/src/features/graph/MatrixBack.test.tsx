import { cleanup, fireEvent, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { setGraphLevel, setGraphView, resetGraph } from "./graph";
import { LEVEL, MATRIX_VIEW_NAME, VIEW } from "./consts";
import { startPage, usePage } from "../../tests/modules-answer";

usePage(VIEW.matrix);

/** The page as the browser shows it after "back": nothing in memory, only the entry of the history. */
function leaveAndComeBack(): void {
  cleanup();
  resetGraph();
  setGraphLevel(LEVEL.layers);
  setGraphView(VIEW.map);
}

describe("going back to the matrix (ADR 0157)", () => {
  it("brings back the view, the zoom, the search and the selected cell", async () => {
    window.history.replaceState(null, "", "/graph");
    startPage();
    fireEvent.click(await screen.findByRole("button", { name: "Api uses Db: 4" }));
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "Db" } });
    expect(window.location.search).toContain("level=modules");
    expect(window.location.search).toContain("view=matrix");
    expect(window.location.search).toContain("q=Db");
    expect(window.history.state.views[MATRIX_VIEW_NAME].data.selected).toEqual({
      from: "Api",
      to: "Db",
    });

    leaveAndComeBack();
    startPage();

    expect(await screen.findByRole("button", { name: "Api uses Db: 4" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect((screen.getByRole("searchbox") as HTMLInputElement).value).toBe("Db");
  });

  it("drops the selected cell after a new scan but keeps the question", async () => {
    window.history.replaceState(null, "", "/graph");
    startPage();
    fireEvent.click(await screen.findByRole("button", { name: "Api uses Db: 4" }));
    leaveAndComeBack();
    startPage({ snapshot: 6 });
    expect(await screen.findByRole("button", { name: "Api uses Db: 4" })).toHaveAttribute(
      "aria-pressed",
      "false",
    );
    expect(window.location.search).toContain("view=matrix");
  });

  it("removes the look of the matrix from the address when another view is chosen", async () => {
    window.history.replaceState(null, "", "/graph");
    startPage();
    await screen.findByRole("button", { name: "Api uses Db: 4" });
    fireEvent.input(screen.getByRole("searchbox"), { target: { value: "Db" } });
    expect(window.location.search).toContain("q=Db");
    setGraphView(VIEW.map);
    await waitFor(() => expect(window.location.search).not.toContain("q=Db"));
    expect(window.location.search).toContain("level=modules");
  });
});
