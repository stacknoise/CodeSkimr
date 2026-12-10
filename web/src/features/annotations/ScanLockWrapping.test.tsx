import { render, screen } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { openProject } from "../../shared/project/active";
import { NOTE, page, serveBodies, TASK } from "../../tests/annotations";
import { answer, useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { refreshProjects } from "../projects/projects";
import { resetBoard, loadBoard } from "./board";
import { BoardContent } from "./BoardScreen";
import { VIEW } from "./consts";
import { AnnotationPanel } from "./Panel";
import { selectTab } from "./panelState";
import { forgetAnnotations } from "./store";

useServerSession();

const OPEN = 1;
const SCANNED = 2;
const TARGET = { kind: "class", name: "Shop.Domain.Order" };
const REASON = "Not possible while a scan is running.";

afterEach(() => {
  resetBoard();
  forgetAnnotations();
  selectTab("info");
});

/** The project `SCANNED` is scanned (by another program), the open project `OPEN` is not. */
async function oneProjectScans() {
  serveBodies({
    "annotations.list": (body) =>
      answer(body.kind === "task" ? page([TASK]) : page(body.kind === "note" ? [NOTE] : [])),
    "annotations.summary": () => answer(page([])),
    "projects.list": () =>
      answer([projectRow({ id: OPEN }), projectRow({ id: SCANNED, running: true })]),
  });
  await refreshProjects();
  openProject(OPEN);
}

const NO_INSTRUCTIONS = { count: 0, content: null };

describe("the side panel of a card of another project", () => {
  it("is greyed out while that project is scanned, though the open one is not", async () => {
    await oneProjectScans();
    selectTab("notes");
    render(() => (
      <AnnotationPanel
        project={SCANNED}
        target={TARGET}
        info={<p>Info</p>}
        instructions={NO_INSTRUCTIONS}
      />
    ));
    const add = await screen.findByRole("button", { name: "Add note" });
    expect(add).toBeDisabled();
    expect(add).toHaveAttribute("title", REASON);
  });

  it("stays on while only the open project is not the scanned one", async () => {
    await oneProjectScans();
    selectTab("notes");
    render(() => (
      <AnnotationPanel
        project={OPEN}
        target={TARGET}
        info={<p>Info</p>}
        instructions={NO_INSTRUCTIONS}
      />
    ));
    expect(await screen.findByRole("button", { name: "Add note" })).toBeEnabled();
  });
});

describe("the board of a card of another project", () => {
  it("greys out the status of its tasks while that project is scanned", async () => {
    await oneProjectScans();
    await loadBoard(OPEN);
    render(() => <BoardContent project={SCANNED} view={VIEW.tasks} tasks={[TASK]} />);
    const status = await screen.findByRole("combobox", { name: "Status" });
    expect(status).toBeDisabled();
    expect(status).toHaveAttribute("title", REASON);
    const remove = screen.getByRole("button", { name: "Delete" });
    expect(remove).toBeDisabled();
    expect(remove).toHaveAttribute("title", REASON);
  });

  it("keeps the status of the tasks on while only another project is scanned", async () => {
    await oneProjectScans();
    await loadBoard(OPEN);
    render(() => <BoardContent project={OPEN} view={VIEW.tasks} tasks={[TASK]} />);
    expect(await screen.findByRole("combobox", { name: "Status" })).toBeEnabled();
    expect(screen.getByRole("button", { name: "Delete" })).toBeEnabled();
  });
});
