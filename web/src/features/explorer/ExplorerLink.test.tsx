import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { openProject } from "../../shared/project/active";
import { answer, serve, useServerSession } from "../../tests/commands";
import { ExplorerLink } from "./ExplorerLink";

useServerSession();

const PLACE = { id: 7, qualified_name: "Shop.Cart.Add", kind: "method", layer: null };

beforeEach(() => {
  requestFocus(null);
  openProject(1);
});

describe("ExplorerLink", () => {
  it("shows the symbol in the explorer and then runs what the caller wants", async () => {
    serve({
      "explorer.symbol": () => answer({ breadcrumb: [{ id: 3, name: "Cart", kind: "class" }] }),
    });
    const done = vi.fn();
    render(() => (
      <ExplorerLink place={PLACE} onJump={done}>
        Add
      </ExplorerLink>
    ));
    const link = screen.getByTitle("Show Shop.Cart.Add in the explorer");
    fireEvent.click(link);
    await waitFor(() => expect(done).toHaveBeenCalled());
    expect(pendingFocus()).toEqual({ type: 3, member: 7, kind: "method" });
  });
});
