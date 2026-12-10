import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { answer, fetchMock, serve, useServerSession } from "../../tests/commands";
import { chooseProject, chooseTab, SOURCE_LABEL, TAB_SCAN } from "../../tests/pageTabs";
import { refreshProjects } from "./projects";
import { keepScopeDraft } from "./scopeDraft";
import { ProjectsScreen } from "./ProjectsScreen";
import type { ScopeAnswer } from "./scope";
import type { ProjectRow } from "./types";

const TAB_SCOPE = /^(Scope|Umfang)$/;

const ROW: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: null,
  types: 0,
  loc: 0,
  languages: [],
  running: false,
  tools: null,
};

const SCOPE: ScopeAnswer = {
  project: 1,
  live: true,
  scope: { languages: [], folders: ["vendor"] },
  languages: [
    { language: "typescript", files: 120, covered: true },
    { language: "rust", files: 38, covered: true },
  ],
  folders: [
    {
      path: "cli",
      files: 38,
      covered: true,
      left_out: false,
      languages: [{ language: "rust", files: 38 }],
      project_files: ["Cargo.toml"],
    },
    {
      path: "vendor",
      files: 900,
      covered: false,
      left_out: true,
      languages: [{ language: "typescript", files: 900 }],
      project_files: [],
    },
    {
      path: "vendor/lib",
      files: 10,
      covered: false,
      left_out: false,
      languages: [{ language: "typescript", files: 10 }],
      project_files: [],
    },
  ],
  folders_more: 0,
  root_project_files: ["package.json"],
  abapgit: null,
  abapgit_unrecognised: false,
};

useServerSession();

async function openScope(scope: ScopeAnswer = SCOPE): Promise<void> {
  serve({
    "projects.list": () => answer([ROW]),
    "scope.get": () => answer(scope),
    "scope.set": () => answer({ project: 1, scope: SCOPE.scope, changed: true }),
    "projects.rescan": () => answer({ project: 1 }),
  });
  await refreshProjects();
  render(() => <ProjectsScreen />);
  await chooseProject();
  await chooseTab(TAB_SCOPE);
  await screen.findByRole("checkbox", { name: /Rust/ });
}

function calls(id: string): unknown[] {
  return fetchMock.mock.calls
    .filter(([path]) => String(path).endsWith(`/${id}`))
    .map(([, init]) => JSON.parse(String((init as RequestInit).body)));
}

describe("the scope of a project", () => {
  it("shows languages, folders with their level 2 files and what is left out", async () => {
    await openScope();
    expect(screen.getByRole("checkbox", { name: /TypeScript/ })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: /vendor$/ })).not.toBeChecked();
    expect(screen.getByRole("checkbox", { name: /lib$/ })).toBeDisabled();
    expect(screen.getByText("Level 2: Cargo.toml")).toBeInTheDocument();
    expect(screen.getByText("1 of 3 folders")).toBeInTheDocument();
    expect(screen.getByText(/A project of its own is not needed/)).toBeInTheDocument();
  });

  it("narrows the folder tree by the search and keeps the folders above a hit", async () => {
    await openScope();
    fireEvent.input(screen.getByRole("searchbox", { name: "Search folders …" }), {
      target: { value: "lib" },
    });
    expect(screen.queryByRole("checkbox", { name: /cli$/ })).toBeNull();
    expect(screen.getByRole("checkbox", { name: /vendor$/ })).toBeInTheDocument();
    expect(screen.getByRole("checkbox", { name: /lib$/ })).toBeInTheDocument();
    fireEvent.input(screen.getByRole("searchbox", { name: "Search folders …" }), {
      target: { value: "nothing" },
    });
    expect(screen.getByText("No folder matches the search.")).toBeInTheDocument();
  });

  it("folds one folder and all folders shut and open again", async () => {
    await openScope();
    fireEvent.input(screen.getByRole("searchbox", { name: "Search folders …" }), {
      target: { value: "lib" },
    });
    expect(screen.getByRole("button", { name: "Collapse all" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Expand all" })).toHaveAttribute(
      "title",
      "During a search the tree is always open.",
    );
    fireEvent.input(screen.getByRole("searchbox", { name: "Search folders …" }), {
      target: { value: "" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Collapse folder" }));
    expect(screen.queryByRole("checkbox", { name: /lib$/ })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Expand folder" }));
    expect(screen.getByRole("checkbox", { name: /lib$/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Collapse all" }));
    expect(screen.queryByRole("checkbox", { name: /lib$/ })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Expand all" }));
    expect(screen.getByRole("checkbox", { name: /lib$/ })).toBeInTheDocument();
  });

  it("shows the card of an abapGit repository with the objects by type", async () => {
    await openScope({
      ...SCOPE,
      abapgit: {
        starting_folder: "src",
        folder_logic: "prefix",
        configured: false,
        kinds: [
          { kind: "CLAS", objects: 101 },
          { kind: "INTF", objects: 11 },
        ],
        packages: 9,
        source_files: 120,
      },
    });
    expect(screen.getByRole("heading", { name: "abapGit repository" })).toBeInTheDocument();
    expect(
      screen.getByText(/\(prefix folder logic\): 9 packages, 120 files with source/),
    ).toBeInTheDocument();
    expect(screen.getByText(/No \.abapgit\.xml was read/)).toBeInTheDocument();
    expect(screen.getByRole("list", { name: "Objects by type" })).toHaveTextContent("CLAS101");
  });

  it("says that ABAP files were found but no abapGit layout was recognised", async () => {
    await openScope({ ...SCOPE, abapgit_unrecognised: true });
    expect(
      screen.getByRole("heading", { name: "ABAP files found, no abapGit layout recognised" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/the abapGit layout \(starting folder, folder logic\) is not applied/),
    ).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "abapGit repository" })).toBeNull();
  });

  it("names a failed load with its code and the button Copy details", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "scope.get": () => answer({ code: "PRJ-201" }, 404),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    await chooseProject();
    await chooseTab(TAB_SCOPE);
    const alert = await screen.findByRole("alert");
    expect(within(alert).getByText("PRJ-201")).toBeInTheDocument();
    expect(within(alert).getByRole("button", { name: "Copy details" })).toBeInTheDocument();
  });

  it("shows no abapGit card for other projects", async () => {
    await openScope();
    expect(screen.queryByRole("heading", { name: "abapGit repository" })).toBeNull();
  });

  it("names the consequences of a language that is left out and saves, then scans", async () => {
    await openScope();
    expect(screen.getByRole("button", { name: "Save & rescan" })).toBeDisabled();
    fireEvent.click(screen.getByRole("checkbox", { name: /Rust/ }));
    expect(await screen.findByText(/38 files in Rust disappear/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Apply & rescan" }));
    await waitFor(() => expect(calls("scope.set")).toHaveLength(1));
    expect(calls("scope.set")[0]).toEqual({ project: 1, languages: ["rust"], folders: ["vendor"] });
    await waitFor(() => expect(calls("projects.rescan")).toHaveLength(1));
  });

  it("takes all folders back in with the root row and resets a change", async () => {
    await openScope();
    fireEvent.click(screen.getByRole("checkbox", { name: "Take all folders back in" }));
    expect(await screen.findByText(/Taken back in/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    expect(screen.queryByText(/Taken back in/)).not.toBeInTheDocument();
    expect(screen.getByRole("checkbox", { name: /vendor$/ })).not.toBeChecked();
  });

  async function typeInside(): Promise<void> {
    serve({
      "projects.list": () => answer([ROW]),
      "projects.add": () => answer({}),
      "scope.get": () => answer(SCOPE),
    });
    await refreshProjects();
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "New" }));
    fireEvent.input(screen.getByLabelText(SOURCE_LABEL), { target: { value: "/work/shop/cli" } });
    await screen.findByText(/already in the project "shop"/);
  }

  it("covers the folder in the project by default: nothing is added, the tab Scope opens", async () => {
    await typeInside();
    expect(screen.getByRole("radio", { name: /Cover it in the project "shop"/ })).toBeChecked();
    fireEvent.click(screen.getByRole("button", { name: "Continue" }));
    expect(await screen.findByRole("tab", { name: TAB_SCOPE, selected: true })).toBeInTheDocument();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(calls("projects.add")).toHaveLength(0);
  });

  it("adds the folder as a project of its own when the user chooses so; no block", async () => {
    await typeInside();
    fireEvent.click(screen.getByRole("radio", { name: /project of its own anyway/ }));
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    await waitFor(() => expect(calls("projects.add")).toHaveLength(1));
  });
});

afterEach(() => keepScopeDraft(1, null));

async function leaveWithUnsavedChoice(): Promise<void> {
  await openScope();
  fireEvent.click(screen.getByRole("checkbox", { name: /Rust/ }));
  await chooseTab(/^(Scope|Umfang)/);
  await chooseTab(TAB_SCAN);
  expect(screen.getByRole("tab", { name: /Unsaved changes|Ungespeicherte/ })).toBeInTheDocument();
  fireEvent.click(await screen.findByRole("button", { name: /^(New scan|Neuer Scan)$/ }));
  fireEvent.click(screen.getByRole("menuitem", { name: /^(Incremental|Inkrementell)/ }));
}

describe("an unsaved choice of the scope", () => {
  it("asks before a scan and saves the choice first if told to", async () => {
    await leaveWithUnsavedChoice();
    expect(calls("projects.rescan")).toHaveLength(0);
    fireEvent.click(
      screen.getByRole("button", { name: /^(Save and scan|Speichern und scannen)$/ }),
    );
    await waitFor(() => expect(calls("projects.rescan")).toHaveLength(1));
    expect(calls("scope.set")).toEqual([{ project: 1, languages: ["rust"], folders: ["vendor"] }]);
  });

  it("scans with the saved scope if told to, and the choice stays", async () => {
    await leaveWithUnsavedChoice();
    fireEvent.click(screen.getByRole("button", { name: /^(Scan without the changes|Ohne die)/ }));
    await waitFor(() => expect(calls("projects.rescan")).toHaveLength(1));
    expect(calls("scope.set")).toHaveLength(0);
    expect(screen.getByRole("tab", { name: /Unsaved changes|Ungespeicherte/ })).toBeInTheDocument();
  });

  it("stays open with the error when saving fails, and Esc closes it", async () => {
    await leaveWithUnsavedChoice();
    serve({
      "projects.list": () => answer([ROW]),
      "scope.set": () => answer({ code: "PRJ-201" }, 500),
      "projects.rescan": () => answer({ project: 1 }),
    });
    const save = screen.getByRole("button", { name: /^(Save and scan|Speichern und scannen)$/ });
    expect(save).toHaveFocus();
    fireEvent.click(save);
    const alert = await within(screen.getByRole("alertdialog")).findByRole("alert");
    expect(within(alert).getByText("PRJ-201")).toBeInTheDocument();
    expect(calls("projects.rescan")).toHaveLength(0);
    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(calls("projects.rescan")).toHaveLength(0);
  });
});
