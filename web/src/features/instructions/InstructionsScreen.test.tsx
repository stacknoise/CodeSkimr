import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { answer, bodyOf, fetchMock, serve, useServerSession } from "../../tests/commands";
import { InstructionsScreen } from "./InstructionsScreen";
import { resetScreen } from "./testSetup";
import type { Instruction } from "./types";

useServerSession();

const BODY = "### Order\n\nReserve **before** paying.\n\n- No payment first.";

function row(over: Partial<Instruction>): Instruction {
  return {
    approval: "no_person",
    id: 1,
    title: "Order: reserve first",
    text_bytes: 60,
    scope: { kind: "module", name: "Shop.Orders" },
    visibility: "project",
    status: "approved",
    origin: "agent",
    trust: "approved",
    author_name: "Claude Code",
    proposals: 0,
    revision: 5,
    created: 1_700_000_000,
    updated: 1_700_100_000,
    ...over,
  };
}

const ROWS = [
  row({}),
  row({
    id: 2,
    title: "Tests: no real mails",
    scope: { kind: "folder", name: "tests/" },
    status: "proposed",
    author_name: "Cursor",
  }),
  row({
    id: 3,
    title: "Database only through repositories",
    scope: { kind: "project", name: "" },
    origin: "person",
    author_name: "Anton",
    approved_by: "local",
    approval: "person",
  }),
];

function serveAll(extra: Record<string, () => Response> = {}) {
  serve({
    "instructions.list": () => answer({ schema: 1, instructions: ROWS }),
    "instructions.get": () =>
      answer({ schema: 1, instruction: { ...ROWS[0], text: BODY }, proposals: [] }),
    "instructions.settings_get": () =>
      answer({ schema: 1, agent_write: "proposal", values: ["off", "proposal", "direct"] }),
    ...extra,
  });
}

beforeEach(() => {
  resetScreen();
  openProject(7);
});

async function open() {
  render(() => <InstructionsScreen />);
  await screen.findByRole("table");
}

/** Opens the screen, reads the first instruction, opens the editor and types a new text. */
async function editWith(text: string) {
  await open();
  fireEvent.click(screen.getByText("Order: reserve first"));
  await screen.findByText("before");
  fireEvent.click(screen.getByRole("tab", { name: "Edit" }));
  fireEvent.input(screen.getByLabelText("Text (Markdown)"), { target: { value: text } });
}

describe("the list of instructions", () => {
  it("shows every instruction with its scope, author and status, sorted by title", async () => {
    serveAll();
    await open();
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows.map((one) => within(one).getAllByRole("cell")[0]?.textContent)).toEqual([
      "Database only through repositories",
      "Order: reserve first",
      "Tests: no real mails",
    ]);
    expect(within(screen.getByRole("table")).getByText("Proposal")).toBeInTheDocument();
    expect(screen.getByText("3 of 3 instructions")).toBeInTheDocument();
  });

  it("filters by status and asks for the list of the open project", async () => {
    serveAll();
    await open();
    fireEvent.change(screen.getByLabelText("Status"), { target: { value: "proposed" } });
    expect(screen.getByText("1 of 3 instructions")).toBeInTheDocument();
    expect(bodyOf("instructions.list")).toEqual({ project: 7 });
  });
});

describe("reading and editing", () => {
  it("reads one instruction drawn from its Markdown", async () => {
    serveAll();
    await open();
    fireEvent.click(screen.getByText("Order: reserve first"));
    expect(await screen.findByText("before")).toBeInTheDocument();
    expect(screen.getByText("No payment first.")).toBeInTheDocument();
    expect(
      fetchMock.mock.calls.some(
        ([path, init]) =>
          String(path).endsWith("instructions.get") && init.body === '{"project":7,"id":1}',
      ),
    ).toBe(true);
  });

  it("saves a change against the revision it read and shows the saved text", async () => {
    serveAll({
      "instructions.write": () =>
        answer({
          schema: 1,
          result: "saved",
          instruction: { ...ROWS[0], text: "New text", revision: 6 },
          redacted: false,
          outdated: 0,
        }),
    });
    await editWith("New text");
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(await screen.findByText("New text")).toBeInTheDocument();
    expect(bodyOf("instructions.write")).toMatchObject({
      project: 7,
      id: 1,
      base_revision: 5,
      body: "New text",
      scope: { kind: "module", name: "Shop.Orders" },
    });
  });

  it("keeps the proposal from being edited and says why", async () => {
    serveAll({
      "instructions.get": () =>
        answer({ schema: 1, instruction: { ...ROWS[1], text: "x" }, proposals: [] }),
    });
    await open();
    fireEvent.click(screen.getByText("Tests: no real mails"));
    const edit = await screen.findByRole("tab", { name: "Edit" });
    expect(edit).toHaveAttribute("aria-disabled", "true");
    expect(edit).toHaveAttribute("title", expect.stringContaining("reviewed"));
    fireEvent.click(edit);
    expect(screen.getByRole("tab", { name: "Read" })).toHaveAttribute("aria-selected", "true");
  });

  it("writes a new section for all agents", async () => {
    serveAll({
      "instructions.write": () =>
        answer({
          schema: 1,
          result: "saved",
          instruction: { ...ROWS[2], text: "T", id: 9 },
          redacted: false,
          outdated: 0,
        }),
    });
    await open();
    fireEvent.click(screen.getByRole("button", { name: "New section" }));
    const save = screen.getByRole("button", { name: "Save" });
    expect(save).toBeDisabled();
    fireEvent.input(screen.getByLabelText("Title"), { target: { value: "Names" } });
    fireEvent.input(screen.getByLabelText("Text (Markdown)"), { target: { value: "T" } });
    fireEvent.click(save);
    await waitFor(() =>
      expect(bodyOf("instructions.write")).toMatchObject({
        title: "Names",
        visibility: "project",
        scope: { kind: "project", name: "" },
      }),
    );
    expect(bodyOf("instructions.write")).not.toHaveProperty("id");
  });
});

const CONFLICT = "The section was changed while you edited it";

/** The dialog of a conflict, which opens over the popup. */
function conflictDialog(): Promise<HTMLElement> {
  return screen.findByRole("dialog", { name: CONFLICT });
}

describe("a change while editing", () => {
  it("shows both versions and saves nothing until the person decides", async () => {
    let writes = 0;
    serveAll({
      "instructions.write": () => {
        writes += 1;
        return writes === 1
          ? answer({ code: "INS-301" }, 409)
          : answer({
              schema: 1,
              result: "saved",
              instruction: { ...ROWS[0], text: "Mine", revision: 8 },
              redacted: false,
              outdated: 0,
            });
      },
    });
    let reads = 0;
    fetchMock.mockImplementationOnce(() =>
      Promise.resolve(answer({ schema: 1, instructions: ROWS })),
    );
    await editWith("Mine");
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    const dialog = await conflictDialog();
    expect(within(dialog).getByText("Your version")).toBeInTheDocument();
    expect(within(dialog).getByRole("button", { name: "Merge" })).toBeDisabled();
    expect(reads).toBe(0);
    expect(writes).toBe(1);
    fireEvent.click(within(dialog).getByRole("button", { name: "Save my version" }));
    await waitFor(() => expect(writes).toBe(2));
    expect(await screen.findByText("Mine")).toBeInTheDocument();
    await waitFor(() => expect(screen.queryByRole("dialog", { name: CONFLICT })).toBeNull());
  });

  it("goes back to the editor with the draft when the person cancels", async () => {
    serveAll({ "instructions.write": () => answer({ code: "INS-301" }, 409) });
    await editWith("Mine");
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    const dialog = await conflictDialog();
    fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog", { name: CONFLICT })).toBeNull();
    expect(screen.getByLabelText("Text (Markdown)")).toHaveValue("Mine");
  });
});

/** Opens the first instruction and its origin page. */
async function openOrigin() {
  serveAll();
  await open();
  fireEvent.click(screen.getByText("Order: reserve first"));
  await screen.findByText("before");
  fireEvent.click(screen.getByRole("tab", { name: "Origin" }));
}

describe("who approved a text", () => {
  it("names the person in the list and says when no person approved", async () => {
    serveAll();
    await open();
    expect(screen.getByText("approved by local")).toBeInTheDocument();
    expect(screen.getAllByText("no person approved it")).toHaveLength(1);
  });

  it("says a text stored before the approval was recorded is not known, not unapproved", async () => {
    serveAll({
      "instructions.list": () =>
        answer({
          schema: 1,
          instructions: [row({ id: 9, title: "Old text", approval: "unknown" })],
        }),
    });
    await open();
    expect(screen.getByText("approval not known (stored before this version)")).toBeInTheDocument();
    expect(screen.queryByText("no person approved it")).toBeNull();
  });

  it("tells on the origin page that nobody approved a text of an agent", async () => {
    await openOrigin();
    expect(await screen.findByText("Approved by")).toBeInTheDocument();
    expect(screen.getByText(/A person did not approve this text/)).toBeInTheDocument();
  });
});

describe("the origin and deleting", () => {
  it("shows who changed it last and the revision as a counter", async () => {
    await openOrigin();
    expect(await screen.findByText("Revision")).toBeInTheDocument();
    expect(screen.getByText(/a counter for the check of simultaneous changes/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("tab", { name: "Read" }));
    expect(await screen.findByText("before")).toBeInTheDocument();
  });

  it("asks before it deletes and then reads the list again", async () => {
    serveAll({ "instructions.delete": () => answer({ schema: 1, done: true }) });
    await open();
    fireEvent.click(screen.getByText("Order: reserve first"));
    await screen.findByText("before");
    fireEvent.click(screen.getByRole("button", { name: "Delete" }));
    expect(screen.getByRole("alert")).toHaveTextContent('Delete "Order: reserve first" for good?');
    expect(
      fetchMock.mock.calls.some(([path]) => String(path).endsWith("instructions.delete")),
    ).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: "Delete for good" }));
    await waitFor(() => expect(bodyOf("instructions.delete")).toEqual({ project: 7, id: 1 }));
    await waitFor(() => expect(screen.queryByText("before")).toBeNull());
  });
});

describe("the setting of what agents may write", () => {
  it("changes it through the command of the UI and warns about direct writing", async () => {
    serveAll({
      "instructions.settings_set": () =>
        answer({ schema: 1, agent_write: "direct", values: ["off", "proposal", "direct"] }),
    });
    await open();
    fireEvent.change(await screen.findByLabelText("Agents may write"), {
      target: { value: "direct" },
    });
    await waitFor(() =>
      expect(bodyOf("instructions.settings_set")).toEqual({ project: 7, agent_write: "direct" }),
    );
    expect(await screen.findByText(/without your review/)).toBeInTheDocument();
  });
});

describe("keys and unsafe links", () => {
  it("chooses a row with Enter or Space and marks it selected", async () => {
    serveAll();
    await open();
    const target = screen.getByText("Order: reserve first").closest("tr") as HTMLElement;
    expect(target).toHaveAttribute("tabindex", "0");
    fireEvent.keyDown(target, { key: "Enter" });
    expect(await screen.findByText("before")).toBeInTheDocument();
    expect(target).toHaveAttribute("aria-selected", "true");
    const other = screen.getByText("Tests: no real mails").closest("tr") as HTMLElement;
    fireEvent.keyDown(other, { key: " " });
    await waitFor(() => expect(other).toHaveAttribute("aria-selected", "true"));
  });

  it("keeps a javascript: link of an agent as text", async () => {
    serveAll({
      "instructions.get": () =>
        answer({
          schema: 1,
          instruction: {
            ...ROWS[0],
            text: "[click](javascript:alert(1)) and [ok](https://example.org)",
          },
          proposals: [],
        }),
    });
    await open();
    fireEvent.click(screen.getByText("Order: reserve first"));
    await screen.findByText(/javascript:alert/);
    const links = document.querySelectorAll('[role="dialog"] a');
    expect(Array.from(links).map((link) => link.getAttribute("href"))).toEqual([
      "https://example.org",
    ]);
  });
});

describe("the popup", () => {
  it("opens with a double click on the row and with the title, a click only marks the row", async () => {
    serveAll();
    await open();
    const target = screen.getByText("Order: reserve first").closest("tr") as HTMLElement;
    fireEvent.click(target);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(target).toHaveAttribute("aria-selected", "true");
    fireEvent.dblClick(target);
    const dialog = await screen.findByRole("dialog");
    expect(await within(dialog).findByText("before")).toBeInTheDocument();
    expect(within(dialog).getByRole("heading", { name: "Order: reserve first" })).toBeVisible();
  });

  it("closes with Esc and with the cross and leaves the list as it was", async () => {
    serveAll();
    await open();
    fireEvent.click(screen.getByRole("button", { name: "Order: reserve first" }));
    await screen.findByRole("dialog");
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    fireEvent.click(screen.getByRole("button", { name: "Order: reserve first" }));
    fireEvent.click(await screen.findByRole("button", { name: "Close" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.getAllByRole("row")).toHaveLength(4);
  });

  it("keeps the draft when the tab changes and asks before unsaved changes are dropped", async () => {
    serveAll();
    await editWith("Draft");
    fireEvent.click(screen.getByRole("tab", { name: "Origin" }));
    fireEvent.click(screen.getByRole("tab", { name: "Edit" }));
    expect(screen.getByLabelText("Text (Markdown)")).toHaveValue("Draft");
    fireEvent.keyDown(document, { key: "Escape" });
    expect(await screen.findByRole("alert")).toHaveTextContent("unsaved changes");
    fireEvent.click(screen.getByRole("button", { name: "Keep editing" }));
    expect(screen.getByRole("dialog")).toBeInTheDocument();
    fireEvent.keyDown(document, { key: "Escape" });
    fireEvent.click(await screen.findByRole("button", { name: "Discard changes" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("closes without the question after a save, and asks again after a later change", async () => {
    serveAll({
      "instructions.write": () =>
        answer({
          schema: 1,
          result: "saved",
          instruction: { ...ROWS[0], text: "New text", revision: 6 },
          redacted: false,
          outdated: 0,
        }),
    });
    await editWith("New text");
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await screen.findByText("New text");
    fireEvent.click(screen.getByRole("tab", { name: "Edit" }));
    expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
    fireEvent.input(screen.getByLabelText("Text (Markdown)"), { target: { value: "Later" } });
    fireEvent.keyDown(document, { key: "Escape" });
    expect(await screen.findByRole("alert")).toHaveTextContent("unsaved changes");
    fireEvent.click(screen.getByRole("button", { name: "Keep editing" }));
    fireEvent.input(screen.getByLabelText("Text (Markdown)"), { target: { value: "New text" } });
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("keeps Save off until something changed and says why", async () => {
    serveAll();
    await open();
    fireEvent.click(screen.getByText("Order: reserve first"));
    await screen.findByText("before");
    fireEvent.click(screen.getByRole("tab", { name: "Edit" }));
    const save = screen.getByRole("button", { name: "Save" });
    expect(save).toBeDisabled();
    expect(save).toHaveAttribute("title", expect.stringContaining("Nothing changed"));
  });
});

describe("the note that a name is gone", () => {
  it("is a status with a tooltip and goes away when pressed", async () => {
    serveAll({
      "instructions.list": () =>
        answer({
          schema: 1,
          instructions: [row({ scope: { kind: "symbol", name: "Shop.Orders.Place" } })],
        }),
      "explorer.locate": () => answer({ symbol: null }),
    });
    await open();
    fireEvent.click(screen.getByRole("button", { name: "Shop.Orders.Place" }));
    const note = await screen.findByRole("status");
    const hide = within(note).getByRole("button");
    expect(hide).toHaveAttribute("title", "Hide this note");
    fireEvent.click(hide);
    expect(screen.queryByRole("status")).toBeNull();
  });
});
