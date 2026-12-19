import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { bodiesOf, DONE_TASK, MARK, NOTE, page, serveBodies, TASK } from "../../tests/annotations";
import { answer, fetchMock, useServerSession } from "../../tests/commands";
import { resetBoard } from "./board";
import { BoardScreen } from "./BoardScreen";
import { forgetMe } from "./me";
import { forgetAnnotations } from "./store";

useServerSession();

const OTHER = {
  ...TASK,
  id: 5,
  title: "Check the XML output",
  status: "in_progress",
  assignee: "Mara",
  due: null,
  target: { kind: "class", name: "Shop.Billing.InvoiceWriter" },
};

/** Serves the board with the given answer for `annotations.list`, and nothing else of note. */
function serveLists(list: Parameters<typeof serveBodies>[0]["annotations.list"]) {
  serveBodies({
    "annotations.list": list,
    "annotations.summary": () => answer(page([])),
    "auth.me": () => answer({ name: "Mara" }),
  });
}

function serveBoard() {
  serveBodies({
    "annotations.list": (body) => {
      if (body.kind === "task") {
        return answer(page([TASK, OTHER, DONE_TASK]));
      }
      if (body.kind === "note") {
        return answer(page([NOTE]));
      }
      return answer(body.kind === "critical" ? page([MARK]) : page([], null));
    },
    "annotations.update": () => answer(TASK),
    "annotations.delete": () => answer({}),
    "annotations.summary": () => answer(page([])),
    "auth.me": () => answer({ name: "Mara" }),
  });
}

beforeEach(() => {
  openProject(1);
  forgetMe();
});
afterEach(() => {
  resetBoard();
  forgetAnnotations();
});

describe("the board of the tasks", () => {
  it("has a column for each status with its number, and reads the project with three calls", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    expect(await screen.findByRole("heading", { name: "Open (1)" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "In progress (1)" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Done (1)" })).toBeTruthy();
    expect(screen.getByText("Tasks 2 open")).toBeTruthy();
    expect(bodiesOf("annotations.list")).toHaveLength(3);
  });

  it("marks the task of a critical symbol with the shield and its label", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    const card = (await screen.findByText("Add a rounding test")).closest("li")!;
    expect(within(card).getByRole("img", { name: "Critical" })).toBeTruthy();
    const other = screen.getByText("Check the XML output").closest("li")!;
    expect(within(other).queryByRole("img", { name: "Critical" })).toBeNull();
  });

  it("shows the name of the symbol with the path as tooltip, the whole text, and a trash icon", async () => {
    serveBodies({
      "annotations.list": (body) =>
        answer(
          body.kind === "task"
            ? page([{ ...OTHER, text: "A long text that must not be cut off." }])
            : page([], null),
        ),
      "annotations.summary": () => answer(page([])),
      "auth.me": () => answer({ name: "Mara" }),
    });
    render(() => <BoardScreen />);
    const card = (await screen.findByText("Check the XML output")).closest("li")!;
    const name = within(card).getByText("InvoiceWriter");
    expect(name.getAttribute("title")).toBe("Shop.Billing.InvoiceWriter");
    expect(within(card).queryByText("Shop.Billing.InvoiceWriter")).toBeNull();
    expect(within(card).getByText("A long text that must not be cut off.")).toBeTruthy();
    expect(within(card).getByRole("button", { name: "Delete" }).textContent).toBe("");
  });

  it("shows the kind badge of the symbol, as the other views do", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    const card = (await screen.findByText("Add a rounding test")).closest("li")!;
    expect(within(card).getByTitle("class")).toBeTruthy();
  });

  it("filters with switches that say whether they are on", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    await screen.findByText("Add a rounding test");
    const critical = screen.getByRole("button", { name: "Only critical" });
    fireEvent.click(critical);
    expect(critical.getAttribute("aria-pressed")).toBe("true");
    expect(screen.queryByText("Check the XML output")).toBeNull();
    fireEvent.click(critical);
    fireEvent.click(screen.getByRole("button", { name: "Due" }));
    expect(screen.queryByText("Check the XML output")).toBeNull();
    expect(screen.getByText("Add a rounding test")).toBeTruthy();
  });

  it("shows the tasks assigned to the user, whose name auth.me gives", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    await screen.findByText("Add a rounding test");
    const mine = screen.getByRole("button", { name: "Mine" });
    await waitFor(() => expect((mine as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(mine);
    expect(screen.getByText("Check the XML output")).toBeTruthy();
    expect(screen.queryByText("Add a rounding test")).toBeNull();
  });

  it("keeps Mine off, with the reason, when the server does not say who the user is", async () => {
    serveBoard();
    const served = fetchMock.getMockImplementation()!;
    fetchMock.mockImplementation((path: string, init?: RequestInit) =>
      String(path).endsWith("auth.me")
        ? Promise.resolve(answer({ code: "API-201" }, 404))
        : served(path, init),
    );
    render(() => <BoardScreen />);
    await screen.findByText("Add a rounding test");
    expect((screen.getByRole("button", { name: "Mine" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("shows the current status of each task in its status list", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    const values = async (title: string) => {
      const card = (await screen.findByText(title)).closest("li")!;
      return (within(card).getByRole("combobox", { name: "Status" }) as HTMLSelectElement).value;
    };
    expect(await values("Check the XML output")).toBe("in_progress");
    expect(await values("Add a rounding test")).toBe("open");
  });

  it("moves a task to another column with its status list", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    const card = (await screen.findByText("Add a rounding test")).closest("li")!;
    fireEvent.change(within(card).getByRole("combobox", { name: "Status" }), {
      target: { value: "done" },
    });
    await waitFor(() =>
      expect(bodiesOf("annotations.update")).toEqual([{ project: 1, id: 3, status: "done" }]),
    );
  });

  it("switches between the tasks and the notes, and the filters only belong to the tasks", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    await screen.findByText("Add a rounding test");
    expect(screen.getByRole("button", { name: "Only critical" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /^Notes 1/ }));
    expect(await screen.findByText(/Discount before/)).toBeTruthy();
    expect(screen.queryByText("Add a rounding test")).toBeNull();
    expect(screen.queryByRole("button", { name: "Only critical" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: /^Tasks/ }));
    expect(await screen.findByText("Add a rounding test")).toBeTruthy();
  });

  it("lists the critical symbols with their reason, and says so when there are none", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    await screen.findByText("Add a rounding test");
    fireEvent.click(screen.getByRole("button", { name: /^Critical 1/ }));
    expect(await screen.findByText("Money moves here.")).toBeTruthy();
    expect(screen.queryByText("Add a rounding test")).toBeNull();
  });

  it("shows a hint in the critical view when nothing is marked", async () => {
    serveLists(() => answer(page([], null)));
    render(() => <BoardScreen />);
    fireEvent.click(await screen.findByRole("button", { name: /^Critical 0/ }));
    expect(await screen.findByText(/Nothing is marked as critical yet/)).toBeTruthy();
  });

  it("reads the notes page by page: the number is known up front, more follow on a click", async () => {
    const second = { ...NOTE, id: 99, text: "Second page note" };
    serveLists((body) => {
      if (body.kind === "note") {
        return answer(
          body.offset === 0
            ? { ...page([NOTE], 1), total: 2 }
            : { ...page([second]), total: 2, offset: 1 },
        );
      }
      return answer(page(body.kind === "task" ? [TASK] : [], null));
    });
    render(() => <BoardScreen />);
    fireEvent.click(await screen.findByRole("button", { name: /^Notes 2/ }));
    expect(await screen.findByText(/Discount before/)).toBeTruthy();
    expect(screen.queryByText("Second page note")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Show more notes (1 of 2)" }));
    expect(await screen.findByText("Second page note")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Show more notes/ })).toBeNull();
    expect(bodiesOf("annotations.list").filter((body) => body.kind === "note")).toEqual([
      { project: 1, kind: "note", offset: 0, limit: 100 },
      { project: 1, kind: "note", offset: 1, limit: 100 },
    ]);
  });

  it("deletes a note or a task only after a second click", async () => {
    serveBoard();
    render(() => <BoardScreen />);
    fireEvent.click(await screen.findByRole("button", { name: /^Notes 1/ }));
    const card = (await screen.findByText(/Discount before/)).closest("li")!;
    fireEvent.click(within(card).getByRole("button", { name: "Delete" }));
    expect(bodiesOf("annotations.delete")).toEqual([]);
    fireEvent.click(within(card).getByRole("button", { name: "Delete for good?" }));
    await waitFor(() =>
      expect(bodiesOf("annotations.delete")).toEqual([{ project: 1, id: NOTE.id }]),
    );
  });

  it("says so when a note cannot be deleted, and names the delete button after the symbol", async () => {
    serveBodies({
      "annotations.list": (body) => answer(body.kind === "note" ? page([NOTE]) : page([], null)),
      "annotations.summary": () => answer(page([])),
      "annotations.delete": () => answer({ code: "ANN-102" }, 404),
    });
    render(() => <BoardScreen />);
    fireEvent.click(await screen.findByRole("button", { name: /^Notes 1/ }));
    const group = await screen.findByRole("group", { name: NOTE.target.name });
    fireEvent.click(within(group).getByRole("button", { name: "Delete" }));
    fireEvent.click(within(group).getByRole("button", { name: "Delete for good?" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByText("The entry could not be deleted.")).toBeTruthy();
  });

  it("says so when the server has no tasks or cannot be read", async () => {
    serveBodies({});
    render(() => <BoardScreen />);
    expect(await screen.findByText("The tasks could not be read.")).toBeTruthy();
  });
});
