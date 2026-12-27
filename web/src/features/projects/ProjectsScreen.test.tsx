import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { setLanguage } from "../../shared/i18n/i18n";
import { activeProject, openProject } from "../../shared/project/active";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { currentPath } from "../../app/router";
import { projectTab, selectProject } from "./page";
import { ProjectsScreen } from "./ProjectsScreen";
import { closeRemoveQuestion } from "./RemoveAction";
import {
  addProject,
  cancelRename,
  noteScanReport,
  projectAdding as projectsAddingNow,
  refreshProjects,
  renamingProject,
} from "./projects";
import { UNCHECKED, rescanAsked, rescanned } from "../../tests/scanned";
import { SOURCE_LABEL } from "../../tests/pageTabs";
import type { ProjectRow } from "./types";

const ROW: ProjectRow = {
  id: 1,
  name: "shop",
  kind: "folder",
  location: "/work/shop",
  branch: null,
  commit: null,
  scan: { snapshot: 5, created: 1_800_000_000, mode: "full", files: 3, symbols: 9, references: 4 },
  types: 433,
  loc: 41_208,
  languages: [
    { language: "csharp", files: 3, loc: 38_000, symbols: 10, parse_micros: null, tier: "full" },
    { language: "xaml", files: 1, loc: 3_208, symbols: 10, parse_micros: null, tier: "full" },
  ],
  running: false,
};

useServerSession();
beforeEach(() => {
  closeRemoveQuestion();
  // The first project is chosen, as the screen does after a first visit.
  selectProject(1);
});
afterEach(cancelRename);

/** Opens the screen without projects and types the path of a folder into the source field. */
async function typeShopSource() {
  render(() => <ProjectsScreen />);
  const field = await screen.findByPlaceholderText(/Paste a folder/);
  fireEvent.input(field, { target: { value: "/work/shop/src" } });
  return { field, name: await screen.findByLabelText(/^Display name/) };
}

/** Opens the window "New project" and types a folder path into it; returns the source field. */
async function typeIntoNewWindow(path: string) {
  fireEvent.click(screen.getByRole("button", { name: "New" }));
  const field = await screen.findByPlaceholderText(/Paste a folder/);
  fireEvent.input(field, { target: { value: path } });
  return field;
}

/** Opens the project "shop", removes it after the confirmation and lets the server answer with
 * `reply`; the list then holds the project "other" only. */
async function removeShopAnswering(reply: object): Promise<void> {
  let removed = false;
  serve({
    "projects.list": () => answer(removed ? [{ ...ROW, id: 2, name: "other" }] : [ROW]),
    "projects.remove": () => {
      removed = true;
      return answer(reply);
    },
  });
  openProject(1);
  render(() => <ProjectsScreen />);
  fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
  fireEvent.click(screen.getByRole("button", { name: "Remove for good" }));
}

describe("ProjectsScreen", () => {
  it("keeps the element of a row when the list is read again, so it keeps its focus", async () => {
    let types = 433;
    serve({ "projects.list": () => answer([{ ...ROW, types }]) });
    render(() => <ProjectsScreen />);
    const entry = await screen.findByRole("button", { name: /Open shop/ });
    entry.focus();
    types = 500;
    await refreshProjects();
    const again = screen.getByRole("button", { name: /Open shop/ });
    expect(again).toBe(entry);
    expect(document.activeElement).toBe(entry);
  });

  it("says how a first project gets here when there is none", async () => {
    serve({ "projects.list": () => answer([]) });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("No projects yet")).toBeInTheDocument();
    expect(screen.getByLabelText(SOURCE_LABEL)).toBeInTheDocument();
  });

  it("lists the projects and shows the page of the selected one", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    expect(await screen.findByRole("heading", { name: "shop" })).toBeInTheDocument();
    expect(screen.getByText("Folder · /work/shop")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open shop" })).toHaveTextContent(/^shopC# · /);
    expect(screen.getByText("433")).toBeInTheDocument();
    expect(screen.getByText("41,208")).toBeInTheDocument();
    expect(screen.getByRole("cell", { name: "92.22 %" })).toBeInTheDocument();
    expect(screen.getByText("current")).toBeInTheDocument();
    expect(screen.getByText(/^1 project · 433 types/)).toBeInTheDocument();
    expect(screen.getByText(/Enter opens/)).toBeInTheDocument();
  });

  it("shows the tier of each language in the table of the overview, and sorts by it", async () => {
    const languages = [
      { language: "csharp", files: 3, loc: 38_000, symbols: 10, parse_micros: null, tier: "full" },
      { language: "go", files: 2, loc: 900, symbols: 4, parse_micros: null, tier: "basic" },
      { language: "xaml", files: 1, loc: 3_208, symbols: 10, parse_micros: null, tier: null },
    ] as const;
    serve({ "projects.list": () => answer([{ ...ROW, languages: [...languages] }]) });
    render(() => <ProjectsScreen />);
    const section = await screen.findByRole("region", { name: "Languages" });
    const table = within(section).getByRole("table");
    expect(within(table).getByRole("button", { name: "Tier" })).toBeInTheDocument();
    const tiers = () =>
      within(table)
        .getAllByRole("row")
        .slice(1)
        .map((row) => within(row).getAllByRole("cell")[2]?.textContent);
    await waitFor(() => expect(tiers()).toHaveLength(3));
    expect([...tiers()].sort()).toEqual(["basic", "full", "—"]);
    fireEvent.click(within(table).getByRole("button", { name: "Tier" }));
    // Ascending by the shown text; a language without a tier comes last.
    expect(tiers()).toEqual(["basic", "full", "—"]);
    fireEvent.click(within(table).getByRole("button", { name: "Tier" }));
    expect(tiers()).toEqual(["full", "basic", "—"]);
  });

  it("shows the state of a project by words, not only by the colour of its dot", async () => {
    serve({
      "projects.list": () =>
        answer([
          { ...ROW, running: true },
          { ...ROW, id: 2, name: "new", scan: null, types: 0, loc: 0, languages: [] },
        ]),
    });
    render(() => <ProjectsScreen />);
    expect(await screen.findByRole("img", { name: "scan running" })).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "not scanned" })).toBeInTheDocument();
  });

  it("tells that a .codeskimr.toml in the repository of a Git project is ignored", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, kind: "git", ignored_repo_file: "adoptable" }]),
    });
    render(() => <ProjectsScreen />);
    expect(
      await screen.findByText("The .codeskimr.toml in the repository is ignored"),
    ).toBeInTheDocument();
  });

  it("takes the repository file over and scans the project again", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, kind: "git", ignored_repo_file: "adoptable" }]),
      "projects.adopt_repo_file": () => answer({ project: 1 }),
      "projects.rescan": () => answer(rescanned(1)),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Take over the repository file" }));
    expect(await screen.findByText(/Taken over\./)).toBeInTheDocument();
    await rescanAsked();
    expect(bodyOf("projects.adopt_repo_file")).toEqual({ project: 1 });
    expect(bodyOf("projects.rescan")).toMatchObject({ project: 1, level2: false });
  });

  it("says why the repository file was not taken over and does not scan", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, kind: "git", ignored_repo_file: "adoptable" }]),
      "projects.adopt_repo_file": () => answer({ code: "PRJ-112" }, 400),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Take over the repository file" }));
    expect(await screen.findByText(/local project file already/)).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.rescan"))).toBe(
      false,
    );
  });

  it("marks the local project file with a chip, not a banner, when the repository file was taken over", async () => {
    serve({
      "projects.list": () =>
        answer([
          {
            ...ROW,
            kind: "git",
            ignored_repo_file: "local_exists",
            local_places: {
              clone: { path: "C:\\demo\\git\\abc", present: true },
              project_file: { path: "C:\\demo\\project-files\\1", present: true },
            },
          },
        ]),
    });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("Taken over from Git once")).toBeInTheDocument();
    expect(screen.queryByText("The .codeskimr.toml was taken over locally.")).toBeNull();
    expect(screen.queryByText("The .codeskimr.toml in the repository is ignored")).toBeNull();
    expect(screen.queryByRole("button", { name: "Take over the repository file" })).toBeNull();
  });

  it("shows no note about the repository file when there is none", async () => {
    serve({ "projects.list": () => answer([{ ...ROW, kind: "git" }]) });
    render(() => <ProjectsScreen />);
    await screen.findByRole("heading", { name: "shop" });
    await waitFor(() => expect(screen.queryByText(/is ignored/)).toBeNull());
  });

  it("shows the database of the project where the server tells it", async () => {
    serve({
      "projects.list": () =>
        answer([
          {
            ...ROW,
            database: { path: "/data/projects/1.db", size_bytes: 432_013_312, state: "ok" },
          },
        ]),
    });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("/data/projects/1.db")).toBeInTheDocument();
    expect(screen.getByText("Size 412 MB")).toBeInTheDocument();
    expect(screen.getByText("present")).toBeInTheDocument();
  });

  it("says that the database file cannot be read, with its path", async () => {
    serve({
      "projects.list": () =>
        answer([
          {
            ...ROW,
            database: { path: "/data/projects/9.db", size_bytes: 512, state: "unreadable" },
          },
        ]),
    });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("/data/projects/9.db")).toBeInTheDocument();
    expect(screen.getByText("File not readable")).toBeInTheDocument();
  });

  it("says that the database is not known yet while the server sends no field", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText("Not available yet.")).toBeInTheDocument();
  });

  it("adds a project and reads the list again", async () => {
    let added = false;
    serve({
      "projects.list": () => answer(added ? [ROW] : []),
      "projects.add": () => {
        added = true;
        return answer({
          project: 1,
          snapshot: 5,
          files: 3,
          symbols: 9,
          references: 4,
          seconds: 1.4,
          tools: UNCHECKED,
        });
      },
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: " /work/shop " } });
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    expect(await screen.findByRole("button", { name: "Open shop" })).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("projects.add"));
    expect(JSON.parse(call?.[1].body)).toEqual({ source: "/work/shop", branch: "main" });
    // The form closes once the project is there.
    await waitFor(() => expect(field).not.toBeInTheDocument());
  });

  it("closes the window New project once a project is added to a list that is not empty", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "projects.add": () => answer(rescanned(2)),
    });
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    fireEvent.click(screen.getByRole("button", { name: "New" }));
    fireEvent.input(screen.getByPlaceholderText(/Paste a folder/), {
      target: { value: "/work/other" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "New project" })).toBeNull());
  });

  it("fills the display name from the source and sends it only when the user typed one", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.suggest_name": () => answer({ name: "shop/src" }),
      "projects.add": () =>
        answer({
          project: 1,
          snapshot: 5,
          files: 3,
          symbols: 9,
          references: 4,
          seconds: 1,
          tools: UNCHECKED,
        }),
    });
    const { field, name } = await typeShopSource();
    await waitFor(() => expect((name as HTMLInputElement).value).toBe("shop/src"));
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    await waitFor(() => expect((field as HTMLInputElement).value).toBe(""));
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("projects.add"));
    expect(JSON.parse(call?.[1].body)).toEqual({ source: "/work/shop/src", branch: "main" });
  });

  it("asks again for the display name when the server is busy and does not leave the field empty", async () => {
    let calls = 0;
    serve({
      "projects.list": () => answer([]),
      "projects.suggest_name": () => {
        calls += 1;
        return calls === 1 ? answer({ code: "API-502" }, 502) : answer({ name: "shop/src" });
      },
    });
    const { field, name } = await typeShopSource();
    await waitFor(() => expect((name as HTMLInputElement).value).toBe("shop/src"), {
      timeout: 3000,
    });
    expect(calls).toBe(2);
  });

  it("keeps a window opened after the first one closed while its add was still running", async () => {
    let finishAdd: (response: Response) => void = () => undefined;
    serve({
      "projects.list": () => answer([ROW]),
      "projects.suggest_name": () => answer({ name: "x" }),
    });
    const served = fetchMock.getMockImplementation();
    fetchMock.mockImplementation((path: string) =>
      path.endsWith("projects.add")
        ? new Promise<Response>((resolve) => (finishAdd = resolve))
        : served?.(path),
    );
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    await typeIntoNewWindow("/work/first");
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    // The scan report selects the new project, which closes the window while the add runs on.
    selectProject(2);
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "New project" })).toBeNull());
    const second = await typeIntoNewWindow("/work/second");
    finishAdd(
      answer({
        project: 2,
        snapshot: 5,
        files: 3,
        symbols: 9,
        references: 4,
        seconds: 1,
        tools: UNCHECKED,
      }),
    );
    await waitFor(() => expect(projectsAddingNow()).toBe(false));
    // The add reads the list once more before it answers the form.
    await new Promise((resolve) => setTimeout(resolve, 100));
    expect((second as HTMLInputElement).value).toBe("/work/second");
  });

  it("asks for no name while a network path is typed", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.suggest_name": () => answer({ name: "x" }),
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: "\\\\server\\share\\src" } });
    await new Promise((resolve) => setTimeout(resolve, 450));
    expect(
      fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.suggest_name")),
    ).toBe(false);
  });

  it("renames a project, and keeps the typed name when the list is read again", async () => {
    let name = "shop";
    serve({
      "projects.list": () => answer([{ ...ROW, name }]),
      "projects.rename": () => {
        name = "Webshop";
        return answer({ project: 1, name });
      },
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Rename shop" }));
    const input = screen.getByLabelText("New display name for shop");
    fireEvent.input(input, { target: { value: "Webshop" } });
    await refreshProjects();
    expect((screen.getByLabelText("New display name for shop") as HTMLInputElement).value).toBe(
      "Webshop",
    );
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("heading", { name: "Webshop" })).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("projects.rename"));
    expect(JSON.parse(call?.[1].body)).toEqual({ project: 1, name: "Webshop" });
  });

  it("shows that the name is being saved while the store is busy, and saves it once", async () => {
    let release: () => void = () => undefined;
    const busy = new Promise<void>((resolve) => {
      release = resolve;
    });
    let saves = 0;
    fetchMock.mockImplementation(async (path: string) => {
      if (String(path).endsWith("projects.rename")) {
        saves += 1;
        await busy;
        return answer({ project: 1, name: "shop" });
      }
      return answer([ROW]);
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Rename shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    const saving = await screen.findByRole("button", { name: "Saving" });
    expect(saving).toBeDisabled();
    fireEvent.submit(saving.closest("form") as HTMLFormElement);
    release();
    await waitFor(() => expect(renamingProject()).toBeNull());
    expect(saves).toBe(1);
  });

  it("closes an open name edit when the screen is left", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    const view = render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Rename shop" }));
    expect(renamingProject()).not.toBeNull();
    view.unmount();
    expect(renamingProject()).toBeNull();
  });

  it("closes the name edit of a project that is removed", async () => {
    let removed = false;
    serve({
      "projects.list": () => answer(removed ? [] : [ROW]),
      "projects.remove": () => {
        removed = true;
        return answer({ project: 1 });
      },
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Rename shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove project shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove for good" }));
    await waitFor(() => expect(renamingProject()).toBeNull());
  });

  it("shows why a name was refused and keeps the edit open", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "projects.rename": () => answer({ code: "PRJ-102" }, 400),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Rename shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(screen.getByLabelText("New display name for shop")).toBeInTheDocument();
  });

  it("tells a refusal in words and keeps what was typed", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.add": () => answer({ code: "PRJ-101" }, 400),
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: "nowhere" } });
    fireEvent.click(screen.getByRole("button", { name: "Add and scan" }));
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("neither an existing folder");
    // The refusal carries its code and the button "Copy details" (blueprint 11.5).
    expect(within(alert).getByText("PRJ-101")).toBeInTheDocument();
    expect(within(alert).getByRole("button", { name: "Copy details" })).toBeInTheDocument();
    expect((field as HTMLInputElement).value).toBe("nowhere");
  });

  it("puts a dropped path into the field, and explains a folder without one", async () => {
    serve({ "projects.list": () => answer([]) });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    const drop = (types: Record<string, string>, files: number) => {
      const event = new Event("drop", { cancelable: true });
      Object.assign(event, {
        dataTransfer: {
          getData: (type: string) => types[type] ?? "",
          files: { length: files },
          items: { length: files },
        },
      });
      window.dispatchEvent(event);
    };
    drop({ "text/uri-list": "file:///work/shop" }, 0);
    expect((field as HTMLInputElement).value).toBe("/work/shop");
    drop({}, 1);
    expect(await screen.findByText(/does not reveal where/)).toBeInTheDocument();
  });

  it("shows the tab Scan of the selected project on R and moves with the arrow keys", async () => {
    serve({ "projects.list": () => answer([ROW, { ...ROW, id: 2, name: "zeta" }]) });
    render(() => <ProjectsScreen />);
    await screen.findByText("zeta");
    fireEvent.keyDown(document, { key: "ArrowDown" });
    fireEvent.keyDown(document, { key: "ArrowDown" });
    fireEvent.keyDown(document, { key: "r" });
    expect(projectTab()).toBe("scan");
    expect(screen.getByRole("region", { name: "zeta" })).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.rescan"))).toBe(
      false,
    );
  });

  it("scans the highlighted project, not the one that is open", async () => {
    serve({
      "projects.list": () => answer([ROW, { ...ROW, id: 2, name: "zeta" }]),
      "projects.rescan": () => answer(rescanned(2)),
    });
    // The tab Scan of the open project is shown; the page stays when the other one is chosen.
    openProject(1);
    selectProject(1, "scan");
    render(() => <ProjectsScreen />);
    await screen.findByText("zeta");
    await screen.findByRole("button", { name: "New scan" });
    fireEvent.click(await screen.findByRole("button", { name: /Open zeta/ }));
    fireEvent.click(await screen.findByRole("button", { name: "New scan" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: /Incremental/ }));
    await rescanAsked();
    expect(bodyOf("projects.rescan")).toMatchObject({ project: 2 });
  });

  it("has no scan button in the head of the page", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    expect(screen.queryByRole("button", { name: "Scan shop again" })).toBeNull();
  });

  it("ignores the report of a project that was known before when a new one is added", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    const before = currentPath();
    const adding = addProject("/work/new", "main");
    noteScanReport(ROW.id);
    expect(currentPath()).toBe(before);
    await adding;
  });

  it("shows the tab Scan of a new project with its first report", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    const adding = addProject("/work/new", "main");
    noteScanReport(7);
    expect(currentPath()).toBe("/");
    expect(projectTab()).toBe("scan");
    expect(activeProject()).toBe(7);
    await adding;
  });

  it("leaves the keys alone while typing in a field", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "New" }));
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.keyDown(field, { key: "r" });
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.rescan"))).toBe(
      false,
    );
  });

  it("leaves Enter to a focused button instead of opening the project", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    await screen.findByRole("button", { name: "Open shop" });
    fireEvent.click(screen.getByRole("button", { name: "New" }));
    fireEvent.keyDown(document, { key: "ArrowDown" });
    const button = screen.getByRole("button", { name: "Add and scan" });
    const allowed = fireEvent.keyDown(button, { key: "Enter", cancelable: true });
    expect(allowed).toBe(true);
  });

  it("speaks German when the language is German", async () => {
    setLanguage("de");
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    expect(await screen.findByText(/^1 Projekt · 433 Typen/)).toBeInTheDocument();
    expect(screen.getByText(/Enter öffnet/)).toBeInTheDocument();
    expect(screen.getByText("aktuell")).toBeInTheDocument();
    expect(screen.getByText("41.208")).toBeInTheDocument();
  });

  it("asks before it removes a project and leaves it alone when the user cancels", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    expect(screen.getByText(/The project file .*is deleted/)).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.getByRole("button", { name: "Remove project shop" })).toBeInTheDocument();
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.remove"))).toBe(
      false,
    );
  });

  /** An instruction as `instructions.list` gives it, with the fields the dialog reads. */
  const instruction = (status: string, proposals: number) => ({ status, proposals });

  it("names the instructions and proposals that the removal takes with it", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "instructions.list": () =>
        answer({
          schema: 1,
          instructions: [
            instruction("approved", 1),
            instruction("approved", 0),
            instruction("proposed", 0),
          ],
        }),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    expect(await screen.findByText(/2 approved instructions and 2 open proposals/)).toBeVisible();
  });

  it("says nothing about instructions when the project has none or they cannot be read", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "instructions.list": () => answer({ schema: 1, instructions: [] }),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    await waitFor(() =>
      expect(
        fetchMock.mock.calls.some(([path]) => String(path).endsWith("instructions.list")),
      ).toBe(true),
    );
    expect(screen.queryByText(/approved instruction/)).toBeNull();
    expect(screen.getByRole("button", { name: "Remove for good" })).toBeVisible();
  });

  it("keeps the removal question open while the list is read again during a scan", async () => {
    let files = 3;
    serve({
      "projects.list": () => answer([{ ...ROW, scan: { ...ROW.scan!, files: files++ } }]),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    expect(screen.getByRole("button", { name: "Remove for good" })).toBeVisible();
    await refreshProjects();
    await refreshProjects();
    expect(screen.getByRole("button", { name: "Remove for good" })).toBeVisible();
    expect(screen.getByRole("button", { name: "Cancel" })).toBeVisible();
  });

  it("locks the row and says so while the project is removed and the list is read again", async () => {
    let finish: (value: Response) => void = () => undefined;
    fetchMock.mockImplementation((path: string) =>
      path.endsWith("projects.remove")
        ? new Promise<Response>((resolve) => (finish = resolve))
        : Promise.resolve(answer([{ ...ROW }])),
    );
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove for good" }));
    await refreshProjects();
    expect(screen.getAllByText("Removing …").length).toBeGreaterThan(0);
    expect(screen.queryByRole("button", { name: "Remove for good" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Rename shop" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Scan shop again" })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open shop" })).toBeDisabled();
    finish(answer({ project: 1 }));
    await waitFor(() => expect(screen.queryAllByText("Removing …")).toHaveLength(0));
  });

  it("offers only the removal for a removal that was interrupted", async () => {
    serve({
      "projects.list": () => answer([{ ...ROW, removing: true, interrupted: true }]),
    });
    render(() => <ProjectsScreen />);
    expect((await screen.findAllByText("Removal interrupted")).length).toBeGreaterThan(0);
    expect(screen.getByRole("button", { name: "Remove project shop" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Rename shop" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Scan shop again" })).not.toBeInTheDocument();
  });

  it("shows a removal that the server reports, not a running scan", async () => {
    serve({ "projects.list": () => answer([{ ...ROW, running: false, removing: true }]) });
    render(() => <ProjectsScreen />);
    expect((await screen.findAllByText("Removing …")).length).toBeGreaterThan(0);
    expect(screen.queryByText("scan running")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Remove project shop" })).not.toBeInTheDocument();
  });

  it("closes the question when the screen is left", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    const view = render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    view.unmount();
    render(() => <ProjectsScreen />);
    expect(await screen.findByRole("button", { name: "Remove project shop" })).toBeVisible();
  });

  it("removes a project after the confirmation, reads the list again and closes it", async () => {
    await removeShopAnswering({ project: 1 });
    await waitFor(() => expect(screen.queryByText("shop")).not.toBeInTheDocument());
    expect(screen.getByText("other")).toBeInTheDocument();
    const call = fetchMock.mock.calls.find(([path]) => String(path).endsWith("projects.remove"));
    expect(JSON.parse(call?.[1].body)).toEqual({ project: 1 });
    expect(activeProject()).toBeNull();
  });

  it("names the folder of a clone that could not be deleted, so the user can delete it", async () => {
    const folder = "C:\\data\\git\\abc123";
    await removeShopAnswering({ project: 1, left_behind: folder });
    expect(await screen.findByText(folder)).toBeInTheDocument();
    expect(screen.getByRole("alert")).toHaveTextContent("could not be deleted");
  });

  it("keeps the active project when another one is removed", async () => {
    serve({
      "projects.list": () => answer([ROW, { ...ROW, id: 2, name: "other" }]),
      "projects.remove": () => answer({ project: 2 }),
    });
    openProject(1);
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Open other" }));
    fireEvent.click(await screen.findByRole("button", { name: "Remove project other" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove for good" }));
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("projects.remove"))).toBe(
        true,
      ),
    );
    expect(activeProject()).toBe(1);
  });

  it("puts the focus on Cancel in the removal dialog and closes it on Esc", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("keeps Tab inside the removal dialog and gives the focus back when it closes", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    const trigger = await screen.findByRole("button", { name: "Remove project shop" });
    trigger.focus();
    fireEvent.click(trigger);
    const cancel = screen.getByRole("button", { name: "Cancel" });
    const remove = screen.getByRole("button", { name: "Remove for good" });
    expect(cancel).toHaveFocus();
    fireEvent.keyDown(document, { key: "Tab" });
    remove.focus();
    fireEvent.keyDown(document, { key: "Tab" });
    expect(cancel).toHaveFocus();
    fireEvent.keyDown(document, { key: "Tab", shiftKey: true });
    expect(remove).toHaveFocus();
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(trigger).toHaveFocus();
  });

  it("opens the modal window New project empty and gives the focus back to New", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    const open = await screen.findByRole("button", { name: "New" });
    open.focus();
    fireEvent.click(open);
    const field = screen.getByLabelText(SOURCE_LABEL);
    expect(screen.getByRole("dialog")).toHaveAttribute("aria-modal", "true");
    expect(field).toHaveValue("");
    fireEvent.input(field, { target: { value: "/work/typed" } });
    fireEvent.keyDown(document, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(open).toHaveFocus();
    fireEvent.click(open);
    expect(screen.getByLabelText(SOURCE_LABEL)).toHaveValue("");
  });

  it("closes the window New project with its Cancel button", async () => {
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "New" }));
    expect(screen.getByRole("dialog")).toBeInTheDocument();
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("shows why a removal failed and keeps the project", async () => {
    serve({
      "projects.list": () => answer([ROW]),
      "projects.remove": () => answer({ code: "PRJ-302" }, 409),
    });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Remove project shop" }));
    fireEvent.click(screen.getByRole("button", { name: "Remove for good" }));
    expect(
      await screen.findByText(
        "A scan for this project is already running, in this or in another program.",
      ),
    ).toBeVisible();
    expect(screen.getByText("shop")).toBeInTheDocument();
  });

  it("offers no removal while a scan of the project runs", async () => {
    serve({ "projects.list": () => answer([{ ...ROW, running: true }]) });
    render(() => <ProjectsScreen />);
    await screen.findByText("scan running");
    expect(screen.queryByRole("button", { name: "Remove project shop" })).not.toBeInTheDocument();
  });

  it("speaks German when the removal is asked for", async () => {
    setLanguage("de");
    serve({ "projects.list": () => answer([ROW]) });
    render(() => <ProjectsScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Projekt shop entfernen" }));
    expect(screen.getByRole("button", { name: "Endgültig entfernen" })).toBeInTheDocument();
  });
  it("tells that a typed folder is an abapGit repository before it is added", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.suggest_name": () => answer({ name: "abap" }),
      "scope.inspect": () =>
        answer({
          abapgit: {
            starting_folder: "src",
            folder_logic: "prefix",
            configured: true,
            kinds: [
              { kind: "CLAS", objects: 5 },
              { kind: "INTF", objects: 2 },
            ],
            packages: 3,
            source_files: 9,
          },
        }),
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: "/work/abap" } });
    expect(await screen.findByText("This is an abapGit repository")).toBeInTheDocument();
    expect(
      screen.getByText(/7 objects in 3 packages, below src \(prefix folder logic\)/),
    ).toBeInTheDocument();
  });

  it("shows no abapGit hint for another folder, and asks nothing for a Git address", async () => {
    serve({
      "projects.list": () => answer([]),
      "projects.suggest_name": () => answer({ name: "x" }),
      "scope.inspect": () => answer({ abapgit: null }),
    });
    render(() => <ProjectsScreen />);
    const field = await screen.findByPlaceholderText(/Paste a folder/);
    fireEvent.input(field, { target: { value: "/work/shop" } });
    await waitFor(() =>
      expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("scope.inspect"))).toBe(
        true,
      ),
    );
    expect(screen.queryByText("This is an abapGit repository")).toBeNull();
    fetchMock.mockClear();
    fireEvent.input(field, { target: { value: "https://example.com/team/shop.git" } });
    await new Promise((resolve) => setTimeout(resolve, 450));
    expect(fetchMock.mock.calls.some(([path]) => String(path).endsWith("scope.inspect"))).toBe(
      false,
    );
  });
});
