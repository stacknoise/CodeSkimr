import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { describe, expect, it } from "vitest";
import { answer, callsOf, fetchMock, useServerSession } from "../../tests/commands";
import { LevelsExportDialog } from "./LevelsExportDialog";
import { LevelsImportDialog } from "./LevelsImportDialog";

useServerSession();

const GROUP = {
  main: 1,
  subs: [
    { project: 2, path: "services/pay" },
    { project: 3, path: "services/search" },
  ],
};

const EXPORT = [{ file: "CLAUDE.md", exists: false, blocked: false }];

/** The listing of each project of the group; project 9 is no part of it and must never be asked. */
const LISTINGS: Record<number, unknown> = {
  1: {
    folder: true,
    import: [
      { path: "CLAUDE.md", bytes: 10, imported: false },
      { path: "services/pay/CLAUDE.md", bytes: 20, imported: false },
      { path: "docs/agents.md", bytes: 30, imported: false },
    ],
    export: EXPORT,
    documents: 2,
    unreviewed_documents: 0,
  },
  2: {
    folder: true,
    import: [{ path: "CLAUDE.md", bytes: 20, imported: false }],
    export: [{ file: "CLAUDE.md", exists: true, blocked: false }],
    documents: 1,
    unreviewed_documents: 0,
  },
  3: { folder: false, import: [], export: [], documents: 0, unreviewed_documents: 0 },
};

function serveGroup(refuse?: { command: string; project: number }) {
  fetchMock.mockImplementation((path: string, init: RequestInit) => {
    const id = path.replace("/api/v1/commands/", "");
    const body = JSON.parse((init.body as string | undefined) ?? "{}") as { project: number };
    if (id === "instructions.files")
      return Promise.resolve(
        answer({ schema: 1, import_max: 1, ...(LISTINGS[body.project] as object) }),
      );
    if (id === refuse?.command && body.project === refuse.project) {
      return Promise.resolve(answer({ code: "INS-104" }, 403));
    }
    if (id === "instructions.export") {
      return Promise.resolve(
        answer({ file: "CLAUDE.md", written: true, exists: false, documents: 1, bytes: 5 }),
      );
    }
    if (id === "instructions.import")
      return Promise.resolve(answer({ schema: 1, redacted: false }));
    return Promise.resolve(answer({ code: "API-201" }, 404));
  });
}

/** Opens the export dialog of the group and waits for its rows. */
async function exportRows() {
  render(() => <LevelsExportDialog group={GROUP} onClose={() => undefined} />);
  const dialog = within(await screen.findByRole("dialog"));
  return { dialog, boxes: await dialog.findAllByRole("checkbox") };
}

/** Opens the import dialog of the group and waits for its rows. */
async function importRows() {
  const onDone = () => undefined;
  render(() => <LevelsImportDialog group={GROUP} onClose={onDone} onDone={onDone} />);
  const dialog = within(await screen.findByRole("dialog"));
  return { dialog, boxes: await dialog.findAllByRole("checkbox") };
}

/** Ticks the existing file of the sub project and writes the two files. */
async function replaceAndWrite() {
  const { dialog, boxes } = await exportRows();
  fireEvent.click(boxes[1] as HTMLElement);
  fireEvent.click(dialog.getByRole("button", { name: "Write 2 files" }));
  await waitFor(() => expect(callsOf("instructions.export")).toHaveLength(2));
  return dialog;
}

const SUB_REFUSED = /Sub project 2: CLAUDE.md could not be handled/;

describe("the export of all levels", () => {
  it("offers one file per level, writes only the ticked ones through their own project", async () => {
    serveGroup();
    const { dialog, boxes } = await exportRows();
    expect(boxes).toHaveLength(3);
    // The main project is ticked, the sub project whose file exists is not, the Git one is off.
    expect(boxes.map((box) => (box as HTMLInputElement).checked)).toEqual([true, false, false]);
    expect(boxes[2]).toBeDisabled();
    fireEvent.click(dialog.getByRole("button", { name: "Write 1 file" }));
    await waitFor(() => expect(callsOf("instructions.export")).toHaveLength(1));
    expect(callsOf("instructions.export")).toEqual([
      { project: 1, file: "CLAUDE.md", replace: false },
    ]);
  });

  it("replaces an existing file only after the person ticked it", async () => {
    serveGroup();
    await replaceAndWrite();
    expect(callsOf("instructions.export")).toContainEqual({
      project: 2,
      file: "CLAUDE.md",
      replace: true,
    });
  });

  it("asks only the projects of the group", async () => {
    serveGroup();
    await exportRows();
    await waitFor(() => expect(callsOf("instructions.files")).toHaveLength(3));
    expect(
      callsOf("instructions.files")
        .map((call) => call.project)
        .sort(),
    ).toEqual([1, 2, 3]);
  });
});

describe("a level that is refused", () => {
  it("does not stop the export of the others and names the refused level", async () => {
    serveGroup({ command: "instructions.export", project: 2 });
    const dialog = await replaceAndWrite();
    expect(await dialog.findByText(SUB_REFUSED)).toBeInTheDocument();
    expect(dialog.getByText(/Main project 1: CLAUDE.md written/)).toBeInTheDocument();
  });

  it("does not stop the import of the others and names the refused level", async () => {
    serveGroup({ command: "instructions.import", project: 2 });
    const { dialog } = await importRows();
    fireEvent.click(dialog.getByRole("button", { name: /Create proposals from 2 files/ }));
    await waitFor(() => expect(callsOf("instructions.import")).toHaveLength(2));
    expect(await dialog.findByText(SUB_REFUSED)).toBeInTheDocument();
  });
});

describe("the lists after the writing", () => {
  it("reads the files of every level again after the export wrote them", async () => {
    serveGroup();
    await replaceAndWrite();
    await waitFor(() => expect(callsOf("instructions.files")).toHaveLength(6));
  });

  it("reads the files again when an import was refused, so that the marks are current", async () => {
    serveGroup({ command: "instructions.import", project: 2 });
    const { dialog } = await importRows();
    fireEvent.click(dialog.getByRole("button", { name: /Create proposals from 2 files/ }));
    await waitFor(() => expect(callsOf("instructions.import")).toHaveLength(2));
    await waitFor(() => expect(callsOf("instructions.files")).toHaveLength(6));
  });
});

describe("the import of all levels", () => {
  it("gives a file of a sub folder to that sub project and never to the main project", async () => {
    serveGroup();
    const { dialog, boxes } = await importRows();
    // CLAUDE.md of the main project, docs/agents.md of the main project, CLAUDE.md of project 2.
    expect(boxes).toHaveLength(3);
    expect(dialog.queryByText("services/pay/CLAUDE.md")).toBeNull();
    fireEvent.click(dialog.getByRole("button", { name: /Create proposals from 2 files/ }));
    await waitFor(() => expect(callsOf("instructions.import")).toHaveLength(2));
    expect(callsOf("instructions.import")).toEqual(
      expect.arrayContaining([
        { project: 1, path: "CLAUDE.md" },
        { project: 2, path: "CLAUDE.md" },
      ]),
    );
  });
});
