import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { pendingFocus, requestFocus } from "../../shared/navigation/navigation";
import { activeProject, closeProject, openProject } from "../../shared/project/active";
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

  it("stays shut with a reason while no project is open", () => {
    closeProject(1);
    render(() => <ExplorerLink place={PLACE}>Add</ExplorerLink>);
    const link = screen.getByRole("button", { name: "Add" }) as HTMLButtonElement;
    expect(link.disabled).toBe(true);
    expect(link.title).toBe("Open a project first, then the symbol can be shown in the explorer.");
  });

  it("shows a failed jump under the button and does not run what the caller wants", async () => {
    serve({ "explorer.symbol": () => answer({ code: "API-101" }, 400) });
    const done = vi.fn();
    render(() => (
      <ExplorerLink place={PLACE} onJump={done}>
        Add
      </ExplorerLink>
    ));
    fireEvent.click(screen.getByRole("button", { name: "Add" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(done).not.toHaveBeenCalled();
  });
});

describe("ExplorerLink of another project", () => {
  it("opens that project so that the explorer looks for the symbol there", async () => {
    serve({ "explorer.symbol": () => answer({ breadcrumb: [] }) });
    const done = vi.fn();
    render(() => (
      <ExplorerLink place={{ ...PLACE, kind: "class" }} project={5} onJump={done}>
        Add
      </ExplorerLink>
    ));
    fireEvent.click(screen.getByRole("button", { name: "Add" }));
    await waitFor(() => expect(done).toHaveBeenCalled());
    expect(activeProject()).toBe(5);
  });

  it("keeps that project open when the jump fails, and says so under the button", async () => {
    serve({ "explorer.symbol": () => answer({ code: "API-101" }, 400) });
    const done = vi.fn();
    render(() => (
      <ExplorerLink place={PLACE} project={5} onJump={done}>
        Add
      </ExplorerLink>
    ));
    fireEvent.click(screen.getByRole("button", { name: "Add" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(activeProject()).toBe(5);
    expect(done).not.toHaveBeenCalled();
  });
});
