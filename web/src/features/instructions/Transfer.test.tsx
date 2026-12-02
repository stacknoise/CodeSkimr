import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { openProject } from "../../shared/project/active";
import type { Instruction } from "./types";
import { resetScreen } from "./testSetup";
import { InstructionsScreen } from "./InstructionsScreen";

useServerSession();

const APPROVED: Instruction = {
  id: 1,
  title: "Order: reserve first",
  text_bytes: 60,
  scope: { kind: "project", name: "" },
  visibility: "project",
  status: "approved",
  origin: "person",
  trust: "approved",
  author_name: "Anton",
  proposals: 0,
  revision: 5,
  created: 1_700_000_000,
  updated: 1_700_100_000,
};

const FILES = {
  schema: 1,
  folder: true,
  import: [
    { path: "CLAUDE.md", bytes: 1200, imported: false },
    { path: "AGENTS.md", bytes: 300, imported: true },
  ],
  export: [
    { file: "CLAUDE.md", exists: true },
    { file: "AGENTS.md", exists: false },
  ],
  import_max: 32768,
};

function serveFiles(files: unknown = FILES, extra: Record<string, () => Response> = {}) {
  serve({
    "instructions.list": () => answer({ schema: 1, instructions: [APPROVED] }),
    "instructions.settings_get": () =>
      answer({ schema: 1, agent_write: "proposal", values: ["off", "proposal", "direct"] }),
    "instructions.files": () => answer(files),
    ...extra,
  });
}

beforeEach(() => {
  resetScreen();
  openProject(7);
});

async function openDialog(button: string) {
  render(() => <InstructionsScreen />);
  await screen.findByRole("table");
  fireEvent.click(screen.getByRole("button", { name: button }));
  return screen.findByRole("dialog");
}

describe("the import of files", () => {
  it("lists the files, imports the chosen ones as proposals and shows the proposals", async () => {
    serveFiles(FILES, {
      "instructions.import": () => answer({ schema: 1, instruction: APPROVED, redacted: false }),
    });
    const dialog = await openDialog("Import");
    expect(await within(dialog).findByText("CLAUDE.md")).toBeInTheDocument();
    expect(within(dialog).getByText("already imported")).toBeInTheDocument();
    expect(within(dialog).getByText(/only a proposal/)).toBeInTheDocument();
    const submit = within(dialog).getByRole("button", { name: "Import 0 files" });
    expect(submit).toBeDisabled();
    fireEvent.click(within(dialog).getByRole("checkbox", { name: /CLAUDE.md/ }));
    fireEvent.click(within(dialog).getByRole("button", { name: "Import 1 file" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(bodyOf("instructions.import")).toEqual({ project: 7, path: "CLAUDE.md" });
    expect(screen.getByRole("tab", { name: /Proposals/ })).toHaveAttribute("aria-selected", "true");
  });

  it("imports a path that was typed and says which file was refused and why", async () => {
    serveFiles(FILES, {
      "instructions.import": () => answer({ code: "INS-104" }, 400),
    });
    const dialog = await openDialog("Import");
    await within(dialog).findByText("CLAUDE.md");
    fireEvent.input(within(dialog).getByLabelText(/Another file/), {
      target: { value: "../secret.md" },
    });
    fireEvent.click(within(dialog).getByRole("button", { name: "Import 1 file" }));
    expect(await within(dialog).findByText("Not imported: ../secret.md")).toBeInTheDocument();
    expect(within(dialog).getByText("INS-104")).toBeInTheDocument();
    expect(screen.getByRole("dialog")).toBeInTheDocument();
  });

  it("says that a project without a folder cannot import and closes with Escape", async () => {
    serveFiles({ ...FILES, folder: false, import: [], export: [] });
    const dialog = await openDialog("Import");
    expect(await within(dialog).findByText(/no folder on this machine/)).toBeInTheDocument();
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});

describe("the export into a file", () => {
  it("warns, asks before it replaces a file and writes only after the confirmation", async () => {
    serveFiles(FILES, {
      "instructions.export": () =>
        answer({
          schema: 1,
          file: "CLAUDE.md",
          written: true,
          exists: false,
          documents: 1,
          bytes: 90,
        }),
    });
    const dialog = await openDialog("Export as Markdown");
    expect(await within(dialog).findByText(/Only approved text is written/)).toBeInTheDocument();
    expect(within(dialog).getByText(/1 approved instruction for all agents/)).toBeInTheDocument();
    const submit = within(dialog).getByRole("button", { name: "Export" });
    expect(submit).toBeDisabled();
    fireEvent.click(
      await within(dialog).findByRole("checkbox", { name: /Replace the existing file CLAUDE.md/ }),
    );
    expect(submit).toBeEnabled();
    fireEvent.click(submit);
    expect(
      await within(dialog).findByText(/CLAUDE.md written with 1 instruction/),
    ).toBeInTheDocument();
    expect(bodyOf("instructions.export")).toEqual({ project: 7, file: "CLAUDE.md", replace: true });
  });

  it("writes a file that does not exist without asking and never asks to replace it", async () => {
    serveFiles(FILES, {
      "instructions.export": () =>
        answer({
          schema: 1,
          file: "AGENTS.md",
          written: true,
          exists: false,
          documents: 1,
          bytes: 90,
        }),
    });
    const dialog = await openDialog("Export as Markdown");
    fireEvent.click(await within(dialog).findByRole("radio", { name: /AGENTS.md/ }));
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
    fireEvent.click(within(dialog).getByRole("button", { name: "Export" }));
    await within(dialog).findByText(/AGENTS.md written/);
    expect(bodyOf("instructions.export")).toEqual({
      project: 7,
      file: "AGENTS.md",
      replace: false,
    });
  });

  it("shows the failure of the server and keeps the dialog", async () => {
    serveFiles(FILES, { "instructions.export": () => answer({ code: "INS-104" }, 400) });
    const dialog = await openDialog("Export as Markdown");
    fireEvent.click(await within(dialog).findByRole("radio", { name: /AGENTS.md/ }));
    fireEvent.click(within(dialog).getByRole("button", { name: "Export" }));
    expect(await within(dialog).findByText("INS-104")).toBeInTheDocument();
    expect(fetchMock).toHaveBeenCalled();
  });
});
