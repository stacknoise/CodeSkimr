import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, bodyOf, serve, useServerSession } from "../../tests/commands";
import { selectProject } from "./page";
import { ProjectsScreen } from "./ProjectsScreen";
import { BRIDGES_ROUTE, EXPLORER_ROUTE } from "../../app/consts";
import { refreshGroups } from "./groups";
import { refreshProjects } from "./projects";
import type { ProjectRow } from "./types";

function row(id: number, name: string, location: string): ProjectRow {
  return {
    id,
    name,
    kind: "folder",
    location,
    branch: null,
    commit: null,
    scan: null,
    types: 0,
    loc: 120,
    languages: [
      { language: "rust", files: 2, loc: 120, symbols: 4, parse_micros: null, tier: "full" },
    ],
    running: false,
  };
}

const ROWS = [row(1, "shop", "/work/shop"), row(2, "backend", "/work/shop/src/backend")];
const GROUPS = [{ main: 1, subs: [{ project: 2, path: "src/backend" }] }];

const BROWSED = {
  supported: true,
  root: "/work/shop",
  folders: [
    { path: "", files: 2, lines: 120, languages: [], markers: [], suggested: false, blocked: null },
    {
      path: "src/web",
      files: 2,
      lines: 80,
      languages: [{ language: "typescript", files: 2 }],
      markers: ["package.json"],
      suggested: true,
      blocked: null,
    },
  ],
};

useServerSession();
beforeEach(() => selectProject(1));

describe("main projects in the list", () => {
  it("shows a main project with its sub projects one level in and its own page", async () => {
    serve({
      "projects.list": () => answer(ROWS),
      "projects.groups": () => answer(GROUPS),
    });
    render(() => <ProjectsScreen />);
    await refreshProjects();
    await refreshGroups();
    const list = await screen.findByRole("navigation");
    expect(await within(list).findByText("Main project")).toBeTruthy();
    expect(within(list).getByText("backend")).toBeTruthy();
    expect(await screen.findByRole("button", { name: "Scan all" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Add sub project" })).toBeTruthy();
    expect(screen.getByText("src/backend")).toBeTruthy();
  });

  it("opens a main project in the bridges and a sub project in the explorer on a double click", async () => {
    serve({
      "projects.list": () => answer(ROWS),
      "projects.groups": () => answer(GROUPS),
    });
    render(() => <ProjectsScreen />);
    await refreshProjects();
    await refreshGroups();
    const list = await screen.findByRole("navigation");
    fireEvent.dblClick(await within(list).findByRole("button", { name: /^Open shop/ }));
    expect(window.location.pathname).toBe(BRIDGES_ROUTE.path);
    fireEvent.dblClick(within(list).getByRole("button", { name: /^Open backend/ }));
    expect(window.location.pathname).toBe(EXPLORER_ROUTE.path);
  });

  it("scans every sub project with Scan all", async () => {
    serve({
      "projects.list": () => answer(ROWS),
      "projects.groups": () => answer(GROUPS),
      "projects.rescan": () => answer({ project: 2 }),
    });
    render(() => <ProjectsScreen />);
    await refreshProjects();
    await refreshGroups();
    fireEvent.click(await screen.findByRole("button", { name: "Scan all" }));
    await waitFor(() => expect(bodyOf("projects.rescan")).toEqual({ project: 2 }));
  });

  it("opens the tree of folders from Add sub project and blocks the folders that exist", async () => {
    serve({
      "projects.list": () => answer(ROWS),
      "projects.groups": () => answer(GROUPS),
      "projects.browse": () => answer(BROWSED),
    });
    render(() => <ProjectsScreen />);
    await refreshProjects();
    await refreshGroups();
    fireEvent.click(await screen.findByRole("button", { name: "Add sub project" }));
    expect(await screen.findByRole("heading", { name: "Choose sub projects" })).toBeTruthy();
    expect(bodyOf("projects.browse")).toMatchObject({ project: 1, taken: ["src/backend"] });
  });
});

describe("removing a main project", () => {
  async function openDialog() {
    serve({
      "projects.list": () => answer(ROWS),
      "projects.groups": () => answer(GROUPS),
      "projects.remove": () => answer({ project: 1 }),
    });
    render(() => <ProjectsScreen />);
    await refreshProjects();
    await refreshGroups();
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    return screen.findByRole("alertdialog");
  }

  it("keeps the sub projects unless the user says otherwise", async () => {
    const dialog = await openDialog();
    expect(within(dialog).getByText(/What happens to the 1 sub projects/)).toBeTruthy();
    fireEvent.click(within(dialog).getByRole("button", { name: "Remove for good" }));
    await waitFor(() => expect(bodyOf("projects.remove")).toEqual({ project: 1, subs: "keep" }));
  });

  it("removes the sub projects too when the choice says so", async () => {
    const dialog = await openDialog();
    fireEvent.change(within(dialog).getByRole("combobox"), { target: { value: "remove" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Remove for good" }));
    await waitFor(() => expect(bodyOf("projects.remove")).toEqual({ project: 1, subs: "remove" }));
  });
});

describe("the window Add project", () => {
  it("opens the tree of folders for several sub projects instead of adding a project", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.groups": () => answer([]),
      "projects.suggest_name": () => answer({ name: "shop" }),
      "projects.folder_dialog": () => answer({ supported: false }),
      "projects.browse": () => answer(BROWSED),
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: "/work/shop" } });
    fireEvent.click(await screen.findByRole("radio", { name: /Several sub projects/ }));
    fireEvent.click(screen.getByRole("button", { name: "Next: choose folders" }));
    expect(await screen.findByRole("heading", { name: "Choose sub projects" })).toBeTruthy();
    expect(bodyOf("projects.browse")).toMatchObject({ source: "/work/shop" });
  });
});
