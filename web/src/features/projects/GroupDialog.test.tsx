import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { describe, expect, it, vi } from "vitest";
import { answer, bodyOf, callsOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { GroupDialog } from "./GroupDialog";
import type { BrowseFolder } from "./groupConsts";
import { newGroup } from "./groups";

function folder(path: string, languages: string[], suggested = false): BrowseFolder {
  return {
    path,
    files: 3,
    lines: 120,
    languages: languages.map((language) => ({ language, files: 3 })),
    markers: suggested ? ["Cargo.toml"] : [],
    suggested,
    blocked: null,
  };
}

const BROWSED = {
  supported: true,
  root: "/work/shop",
  folders: [
    folder("", []),
    folder("src", []),
    folder("src/backend", ["rust"], true),
    folder("src/web", ["typescript"], true),
    folder("docs", ["markdown"]),
  ],
};

const VALUES = { source: "/work/shop", branch: "main", credential: "" };

function show(onClose = vi.fn()) {
  render(() => (
    <GroupDialog
      source={{ ...VALUES, taken: [] }}
      target={newGroup(VALUES, "shop")}
      mainName="shop"
      onClose={onClose}
    />
  ));
  return onClose;
}

useServerSession();

describe("GroupDialog", () => {
  it("lists the folders found and previews the projects that the choice creates", async () => {
    serve({ "projects.browse": () => answer(BROWSED) });
    show();
    fireEvent.click(await screen.findByRole("button", { name: "All suggestions" }));
    expect(await screen.findByDisplayValue("backend")).toBeTruthy();
    expect(screen.getByDisplayValue("web")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Create and scan (2)" })).toBeTruthy();
  });

  it("keeps the focus in the name field while the user renames a project", async () => {
    serve({ "projects.browse": () => answer(BROWSED) });
    show();
    fireEvent.click(await screen.findByRole("checkbox", { name: "backend" }));
    const input = screen.getByDisplayValue("backend") as HTMLInputElement;
    input.focus();
    fireEvent.input(input, { target: { value: "api" } });
    expect(screen.getByDisplayValue("api")).toBe(input);
    expect(document.activeElement).toBe(input);
  });

  it("blocks the folders above and below a chosen folder", async () => {
    serve({ "projects.browse": () => answer(BROWSED) });
    show();
    const box = await screen.findByRole("checkbox", { name: "backend" });
    fireEvent.click(box);
    expect(screen.getByRole("checkbox", { name: "src" })).toHaveProperty("disabled", true);
    expect(screen.getAllByText("contains src/backend")).toHaveLength(2);
  });

  it("creates the main project with the names the user typed and closes", async () => {
    serve({
      "projects.browse": () => answer(BROWSED),
      "projects.add_group": () =>
        answer({ main: 4, subs: [{ project: 5, name: "api", path: "src/backend" }] }),
      "projects.list": () => answer([]),
      "projects.groups": () => answer([]),
      "projects.rescan": () => answer({}),
    });
    const onClose = show();
    fireEvent.click(await screen.findByRole("checkbox", { name: "backend" }));
    fireEvent.input(screen.getByDisplayValue("backend"), { target: { value: "api" } });
    fireEvent.click(screen.getByRole("button", { name: "Create and scan (1)" }));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    expect(bodyOf("projects.add_group")).toEqual({
      source: "/work/shop",
      branch: "main",
      name: "shop",
      subs: [{ name: "api", path: "src/backend" }],
    });
  });

  it("tells the server to stop looking into the folder when the dialog closes", async () => {
    // The walk of the server does not end: only the cancel call is answered.
    fetchMock.mockImplementation((path: string) =>
      path.endsWith("projects.browse")
        ? new Promise<Response>(() => undefined)
        : Promise.resolve(answer({ cancelled: true })),
    );
    const { unmount } = render(() => (
      <GroupDialog
        source={{ ...VALUES, taken: [] }}
        target={newGroup(VALUES, "shop")}
        mainName="shop"
        onClose={vi.fn()}
      />
    ));
    await waitFor(() => expect(callsOf("projects.browse")).toHaveLength(1));
    unmount();
    await waitFor(() => expect(callsOf("projects.browse_cancel")).toHaveLength(1));
    expect(callsOf("projects.browse_cancel")[0]).toEqual({
      request: callsOf("projects.browse")[0]!.request,
    });
  });

  it("keeps the dialog open and says why when the server refuses", async () => {
    serve({
      "projects.browse": () => answer(BROWSED),
      "projects.add_group": () => answer({ code: "PRJ-111" }, 409),
    });
    const onClose = show();
    fireEvent.click(await screen.findByRole("checkbox", { name: "backend" }));
    fireEvent.click(screen.getByRole("button", { name: "Create and scan (1)" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(onClose).not.toHaveBeenCalled();
  });
});
