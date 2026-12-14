import { fireEvent, render, screen, waitFor } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { setLanguage } from "../../shared/i18n/i18n";
import { openProject } from "../../shared/project/active";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { BaselineEntriesDialog } from "./BaselineEntriesDialog";
import { resetConventions } from "./conventions";
import type { BaselineEntries, ConventionsOut, Finding } from "./types";

useServerSession();

const STILL = { rule: "CHK-104", path: "src/a.rs", symbol: "a::run", note: "split later" };
const GONE = { rule: "CHK-102", path: "src/b.rs", symbol: "b::old", note: "" };
const ENTRIES: BaselineEntries = { entries: [STILL, GONE] };

const FOUND: Finding = {
  code: "CHK-104",
  description: "",
  path: "src/a.rs",
  symbol: "a::run",
  line: 1,
  end_line: 60,
  lines: 60,
  max_lines: 40,
  value: null,
  max_value: null,
  literals: null,
  duplicate_of: null,
  similarity_percent: null,
  symbol_ref: null,
  severity: "error",
  known: true,
};

const ANSWER: ConventionsOut = {
  files_checked: 2,
  total: 1,
  known: 1,
  baseline_entries: 2,
  by_severity: {},
  findings: [FOUND],
  unchecked: [],
  unmatched: [],
  not_checked: [],
};

const edits = () =>
  fetchMock.mock.calls.filter(([path]) => String(path).endsWith("conventions.baseline_edit"));

const HELD = {
  held_on: "2026-12-01",
  scanned: true,
  entries: [
    {
      rule: "forbid:A>B",
      from: "A.Run",
      to: "B.Add",
      done: false,
      from_symbol: null,
      to_symbol: null,
    },
    {
      rule: "forbid:A>B",
      from: "A.Old",
      to: "B.Add",
      done: true,
      from_symbol: null,
      to_symbol: null,
    },
  ],
};

const heldEdits = () =>
  fetchMock.mock.calls.filter(([path]) => String(path).endsWith("rules.baseline_edit"));

function serve() {
  fetchMock.mockImplementation((path: string) => {
    const id = String(path);
    if (id.endsWith("conventions.baseline_entries")) return Promise.resolve(answer(ENTRIES));
    if (id.endsWith("rules.baseline_entries")) return Promise.resolve(answer(HELD));
    return Promise.resolve(
      answer(id.endsWith("conventions.check") ? ANSWER : { entries: 1, removed: 1 }),
    );
  });
}

async function open() {
  const onClose = vi.fn();
  render(() => <BaselineEntriesDialog project={7} answer={ANSWER} onClose={onClose} />);
  await screen.findByText("split later");
  return onClose;
}

beforeEach(() => {
  resetConventions();
  openProject(7);
  setLanguage("en");
  serve();
});

describe("the dialog View entries", () => {
  it("lists the entries and says which findings are still there", async () => {
    await open();
    expect(screen.getAllByText("Finding still there")).toHaveLength(2);
    expect(screen.getAllByText("done")).toHaveLength(2);
    expect(screen.getByText("Nothing changed.")).toBeInTheDocument();
    expect(edits()).toHaveLength(0);
  });

  it("only marks an entry for removal and writes after Save", async () => {
    const onClose = await open();
    fireEvent.click(screen.getAllByRole("button", { name: "Remove entry" })[0] as HTMLElement);
    expect(screen.getByText("will be removed")).toBeInTheDocument();
    expect(
      screen.getByText(/its finding is reported as new again|will be removed:/),
    ).toBeInTheDocument();
    expect(edits()).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    const body = JSON.parse(String((edits()[0]?.[1] as { body: string }).body));
    expect(body.project).toBe(7);
    expect(body.remove).toEqual([{ rule: STILL.rule, path: STILL.path, symbol: STILL.symbol }]);
  });

  it("takes the mark back with Undo and Cancel writes nothing", async () => {
    const onClose = await open();
    fireEvent.click(screen.getAllByRole("button", { name: "Remove entry" })[0] as HTMLElement);
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClose).toHaveBeenCalled();
    expect(edits()).toHaveLength(0);
  });

  it("marks every done entry at once", async () => {
    await open();
    fireEvent.click(screen.getByRole("button", { name: "Mark for deletion (1)" }));
    expect(screen.getAllByText("will be removed")).toHaveLength(1);
  });

  it("keeps a note that is edited by double click until Save", async () => {
    await open();
    fireEvent.dblClick(screen.getByText("split later"));
    const input = screen.getByRole("textbox", { name: "Note on a::run" });
    fireEvent.input(input, { target: { value: "ticket 7" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(screen.getByText("1 note changed.")).toBeInTheDocument();
    expect(screen.getByText("ticket 7")).toBeInTheDocument();
    expect(edits()).toHaveLength(0);
  });

  it("filters by state", async () => {
    await open();
    fireEvent.change(screen.getByRole("combobox", { name: "State" }), {
      target: { value: "done" },
    });
    expect(screen.queryByText("split later")).not.toBeInTheDocument();
    expect(screen.getByText("src/b.rs")).toBeInTheDocument();
  });

  it("lists the held violations of the rules on the second tab and saves a removal there", async () => {
    const onClose = await open();
    fireEvent.click(screen.getByRole("tab", { name: /Rules/ }));
    await screen.findByText("Run");
    expect(screen.getByText("Old")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Mark for deletion (1)" }));
    expect(screen.getByText("will be removed")).toBeInTheDocument();
    expect(heldEdits()).toHaveLength(0);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(onClose).toHaveBeenCalled());
    const body = JSON.parse(String((heldEdits()[0]?.[1] as { body: string }).body));
    expect(body.remove).toEqual([{ rule: "forbid:A>B", from: "A.Old", to: "B.Add" }]);
    expect(edits()).toHaveLength(0);
  });
});

describe("BaselineEntriesDialog without a check of the conventions", () => {
  it("opens on the given tab and says what the conventions tab needs", async () => {
    serve();
    render(() => <BaselineEntriesDialog project={7} answer={null} tab="rules" onClose={vi.fn()} />);
    expect(await screen.findByText("Run")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: /Conventions/ }));
    expect(screen.getByText(/have not been checked yet/)).toBeInTheDocument();
  });
});
