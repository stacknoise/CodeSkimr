import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { currentPath } from "../../app/router";
import { setLanguage } from "../../shared/i18n/i18n";
import { answer, bodyOf, callsOf, serve, useServerSession } from "../../tests/commands";
import { enterChange } from "../change/change";
import type { ProjectRow } from "../projects/types";
import { closeReleaseDialog, openReleaseOf } from "./releaseRequest";
import { ReleaseButton } from "./ReleaseHost";
import { Releases } from "./Releases";

const ROW = {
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
} as unknown as ProjectRow;

const release = (snapshot: number, name: string, created: number) => ({
  snapshot,
  name,
  note: null,
  created,
  commit: "6b97a1a1234",
  mode: "full",
  files: 1912,
  symbols: 18_440,
});

const snapshot = (id: number, mode: string, tag: string | null = null) => ({
  snapshot: id,
  scan: id + 100,
  created: 1_800_000_000 + id * 1000,
  commit: "abcdef0123",
  branch: "main",
  tag,
  mode,
  files: 10,
  symbols: 20,
  files_changed: null,
  duration_ms: null,
  program_version: null,
  origin: null,
  confirmed: 0,
  last_confirmed: null,
  scans: [id],
  steps: [],
  languages: [],
});

const RELEASES = {
  schema: 1,
  releases: [release(2, "v2.3.0", 1_800_002_000), release(1, "v2.2.0", 1_800_001_000)],
};
const SNAPSHOTS = {
  schema: 1,
  snapshots: [
    snapshot(4, "incremental"),
    snapshot(3, "full"),
    snapshot(2, "full", "v2.3.0"),
    snapshot(1, "full"),
  ],
};

useServerSession();

function serveReleases(releases = RELEASES) {
  serve({
    "releases.list": () => answer(releases),
    "snapshots.list": () => answer(SNAPSHOTS),
    "releases.suggest_name": () => answer({ name: "v2.4.0" }),
    "releases.name": () => answer({ snapshot: 3 }),
    "releases.clear": () => answer({ snapshot: 2 }),
    "releases.delete": () => answer({ snapshot: 2 }),
    "projects.list": () => answer([]),
  });
}

/** Renders the list of releases and returns its region. */
async function shownList() {
  render(() => <Releases row={ROW} />);
  return within(await screen.findByRole("region", { name: "Releases" }));
}

/** Presses the button `name` of the newest release, which is the first row. */
async function pressFirst(list: ReturnType<typeof within>, name: string) {
  fireEvent.click((await list.findAllByRole("button", { name }))[0] as HTMLElement);
}

beforeEach(() => setLanguage("en"));
afterEach(() => closeReleaseDialog());

describe("the list of releases", () => {
  it("shows the releases newest first with name, origin and scope", async () => {
    serveReleases();
    render(() => <Releases row={ROW} />);
    const list = within(await screen.findByRole("region", { name: "Releases" }));
    expect(await list.findByText("2 releases")).toBeInTheDocument();
    const rows = list.getAllByRole("row").slice(1);
    expect(rows[0]).toHaveTextContent("v2.3.0");
    expect(rows[0]).toHaveTextContent("Tag v2.3.0 · 6b97a1a");
    expect(rows[0]).toHaveTextContent("1,912 files · 18,440 symbols");
    expect(rows[1]).toHaveTextContent("v2.2.0");
    expect(list.queryByText("Size")).toBeNull();
  });

  it("says that there is no data when there is no release", async () => {
    serveReleases({ schema: 1, releases: [] });
    render(() => <Releases row={ROW} />);
    const list = within(await screen.findByRole("region", { name: "Releases" }));
    expect(await list.findByText("No data available")).toBeInTheDocument();
  });

  it("compares a release with the release before it, and not the oldest one", async () => {
    serveReleases();
    render(() => <Releases row={ROW} />);
    const list = within(await screen.findByRole("region", { name: "Releases" }));
    const [newest, oldest] = await list.findAllByRole("button", { name: "Compare" });
    expect(oldest).toBeDisabled();
    fireEvent.click(newest as HTMLElement);
    expect(currentPath()).toBe("/change");
    expect(enterChange()).toEqual({ base: 101, target: 102 });
  });

  it("takes a name off without a question", async () => {
    serveReleases();
    const list = await shownList();
    await pressFirst(list, "Take name off");
    await waitFor(() => expect(callsOf("releases.clear")).toEqual([{ project: 1, snapshot: 2 }]));
  });

  it("deletes only after the name is typed, and sends what was typed", async () => {
    serveReleases();
    await pressFirst(await shownList(), "Delete");
    const dialog = within(await screen.findByRole("dialog"));
    const confirm = dialog.getByRole("button", { name: "Delete" });
    expect(confirm).toBeDisabled();
    fireEvent.input(dialog.getByLabelText("Name of the release"), { target: { value: "v2.3" } });
    expect(confirm).toBeDisabled();
    fireEvent.input(dialog.getByLabelText("Name of the release"), { target: { value: "v2.3.0" } });
    expect(confirm).toBeEnabled();
    fireEvent.click(confirm);
    await waitFor(() =>
      expect(callsOf("releases.delete")).toEqual([{ project: 1, snapshot: 2, typed: "v2.3.0" }]),
    );
  });

  it("says before the name is typed that the newest snapshot cannot be deleted", async () => {
    serve({
      "releases.list": () => answer(RELEASES),
      "snapshots.list": () =>
        answer({ schema: 1, snapshots: [snapshot(2, "full"), snapshot(1, "full")] }),
      "projects.list": () => answer([]),
    });
    await pressFirst(await shownList(), "Delete");
    const dialog = within(await screen.findByRole("dialog"));
    expect(dialog.getByText(/newest snapshot of the project/)).toBeInTheDocument();
  });

  it("does not say it for a release that is not the newest snapshot", async () => {
    serveReleases();
    await pressFirst(await shownList(), "Delete");
    const dialog = within(await screen.findByRole("dialog"));
    expect(dialog.queryByText(/newest snapshot of the project/)).toBeNull();
  });

  it("shows the text of the error code when the delete is refused", async () => {
    serve({
      "releases.list": () => answer(RELEASES),
      "snapshots.list": () => answer(SNAPSHOTS),
      "releases.delete": () => answer({ code: "PRJ-120" }, 400),
      "projects.list": () => answer([]),
    });
    await pressFirst(await shownList(), "Delete");
    const dialog = within(await screen.findByRole("dialog"));
    fireEvent.input(dialog.getByLabelText("Name of the release"), { target: { value: "v2.3.0" } });
    fireEvent.click(dialog.getByRole("button", { name: "Delete" }));
    expect(await dialog.findByRole("alert")).toHaveTextContent(/newest snapshot/i);
  });
});

describe("the dialog Create release scan", () => {
  it("starts with a new scan and offers only snapshots that are no release", async () => {
    serveReleases();
    render(() => <ReleaseButton project={1} />);
    fireEvent.click(screen.getByRole("button", { name: "Create release scan" }));
    const dialog = within(await screen.findByRole("dialog"));
    expect(dialog.getByRole("radio", { name: /Scan anew and completely/ })).toBeChecked();
    const options = await dialog.findAllByRole("option");
    expect(options).toHaveLength(2);
    expect(await dialog.findByDisplayValue("v2.4.0")).toBeInTheDocument();
    expect(dialog.queryByRole("button", { name: /…|\.\.\./ })).toBeNull();
  });

  it("opens from a snapshot with the adopt way chosen and warns about an incremental one", async () => {
    serveReleases();
    render(() => <ReleaseButton project={1} />);
    openReleaseOf(4);
    const dialog = within(await screen.findByRole("dialog"));
    expect(dialog.getByRole("radio", { name: /Adopt an existing snapshot/ })).toBeChecked();
    expect(await dialog.findByText(/came from an incremental scan/)).toBeInTheDocument();
  });

  it("names the chosen snapshot with the typed name and note", async () => {
    serveReleases();
    render(() => <ReleaseButton project={1} />);
    openReleaseOf(3);
    const dialog = within(await screen.findByRole("dialog"));
    const name = await dialog.findByDisplayValue("v2.4.0");
    fireEvent.input(name, { target: { value: "v2.4.0-rc1" } });
    fireEvent.input(dialog.getByLabelText("Note (optional)"), { target: { value: "Christmas" } });
    fireEvent.click(dialog.getByRole("button", { name: "Create release" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("releases.name")).toEqual({
      project: 1,
      snapshot: 3,
      name: "v2.4.0-rc1",
      note: "Christmas",
    });
    expect(callsOf("projects.rescan")).toEqual([]);
  });

  it("refuses a taken name before anything is sent", async () => {
    serveReleases();
    render(() => <ReleaseButton project={1} />);
    openReleaseOf(3);
    const dialog = within(await screen.findByRole("dialog"));
    fireEvent.input(await dialog.findByDisplayValue("v2.4.0"), { target: { value: "v2.3.0" } });
    fireEvent.click(dialog.getByRole("button", { name: "Create release" }));
    expect(await dialog.findByRole("alert")).toHaveTextContent(/Another snapshot of this project/);
    expect(callsOf("releases.name")).toEqual([]);
  });

  it("scans fully, waits for it, then names the newest snapshot", async () => {
    let scanned = false;
    serve({
      "releases.list": () => answer(RELEASES),
      "snapshots.list": () =>
        answer(
          scanned
            ? { schema: 1, snapshots: [snapshot(5, "full"), ...SNAPSHOTS.snapshots] }
            : SNAPSHOTS,
        ),
      "releases.suggest_name": () => answer({ name: null }),
      "projects.rescan": () => {
        scanned = true;
        return answer({
          project: 1,
          snapshot: 5,
          files: 1,
          symbols: 1,
          references: 0,
          seconds: 1,
          tools: { checked_at: null },
        });
      },
      "releases.name": () => answer({ snapshot: 5 }),
      "projects.list": () => answer([]),
    });
    render(() => <ReleaseButton project={1} />);
    fireEvent.click(screen.getByRole("button", { name: "Create release scan" }));
    const dialog = within(await screen.findByRole("dialog"));
    fireEvent.input(await dialog.findByLabelText("Name"), { target: { value: "v2.4.0" } });
    fireEvent.click(dialog.getByRole("button", { name: "Create release" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("projects.rescan")).toMatchObject({ project: 1, full: true });
    expect(bodyOf("releases.name")).toEqual({ project: 1, snapshot: 5, name: "v2.4.0" });
  });

  it("sends the form on the key Enter in the name field", async () => {
    serveReleases();
    render(() => <ReleaseButton project={1} />);
    openReleaseOf(3);
    const dialog = within(await screen.findByRole("dialog"));
    fireEvent.keyDown(await dialog.findByDisplayValue("v2.4.0"), { key: "Enter" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("releases.name")).toMatchObject({ snapshot: 3, name: "v2.4.0" });
  });
});
