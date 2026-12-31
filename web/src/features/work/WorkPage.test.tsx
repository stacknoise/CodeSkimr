import { fireEvent, render, screen } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { closeProject, openProject } from "../../shared/project/active";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { chooseWork, resetWorkPage } from "./page";
import { resetWorks } from "./store";
import { resetTask } from "./task";
import { WorkPage } from "./WorkPage";

useServerSession();

const symbol = (id: number, name: string) => ({
  id,
  kind: "method",
  qualified_name: name,
  signature: null,
  visibility: null,
  path: `src/${name}.cs`,
});
const listed = (items: unknown[]) => ({ total: items.length, is_cut: false, items });

const CHANGES = {
  added: listed([symbol(1, "Sample.Fresh")]),
  changed: listed([]),
  removed: listed([symbol(3, "Sample.Gone")]),
  moved: listed([]),
  layers: { new_violations: [], new_cycles: [] },
};

beforeEach(() => {
  resetWorks();
  resetWorkPage();
  resetTask();
  openProject(1);
});

afterEach(() => closeProject(1));

describe("the page of a work", () => {
  it("asks for the changes of the chosen work and lists its symbols", async () => {
    serve({
      "work.list": () => answer({ enabled: true, follow: true, works: [] }),
      "work.changes": () => answer(CHANGES),
    });
    chooseWork(7);
    render(() => <WorkPage />);
    expect(await screen.findByText("Sample.Fresh")).toBeTruthy();
    expect(screen.getByText("Sample.Gone")).toBeTruthy();
    expect(callsOf("work.changes")[0]).toEqual({ project: 1, work: 7 });
  });

  it("says that there is nothing to compare yet instead of failing", async () => {
    serve({
      "work.list": () => answer({ enabled: true, follow: true, works: [] }),
      "work.changes": () => answer({ code: "CMP-201" }, 404),
    });
    chooseWork(7);
    render(() => <WorkPage />);
    expect(await screen.findByText("Nothing to compare yet")).toBeTruthy();
  });

  it("points back to the list when no work was chosen", () => {
    serve({ "work.list": () => answer({ enabled: true, follow: true, works: [] }) });
    render(() => <WorkPage />);
    expect(screen.getByText(/No work chosen/)).toBeTruthy();
  });
});

const names = (items: string[]) => ({ total: items.length, items });
const REPORT = {
  inside: names(["shop.cart.Cart.total"]),
  beyond: names(["shop.ui.Banner"]),
  unchanged: names(["shop.pricing.Round"]),
};
const TASK = {
  source: "file",
  file: "read",
  text: "Add a shipping fee.",
  modules: ["shop.cart"],
  symbols: ["shop.pricing.Round"],
  report: REPORT,
  changes_cut: false,
};
const NO_TASK = { ...TASK, source: null, file: "missing", text: null, modules: [], symbols: [] };
const NO_CHANGES = { code: "CMP-201" };

async function openTaskTab(task: unknown) {
  serve({
    "work.list": () => answer({ enabled: true, follow: true, works: [] }),
    "work.changes": () => answer(NO_CHANGES, 404),
    "work.task": () => answer(task),
  });
  chooseWork(7);
  render(() => <WorkPage />);
  fireEvent.click(await screen.findByRole("tab", { name: "Task" }));
}

describe("the tab Task of the page of a work", () => {
  it("shows the task text and sorts the changes against it", async () => {
    await openTaskTab(TASK);
    expect(await screen.findByText("Add a shipping fee.")).toBeTruthy();
    expect(screen.getByText("shop.cart.Cart.total")).toBeTruthy();
    expect(screen.getByText("shop.ui.Banner")).toBeTruthy();
    expect(screen.getByText("Expected, but not changed")).toBeTruthy();
    expect(callsOf("work.task")[0]).toEqual({ project: 1, work: 7 });
    expect(callsOf("work.task")).toHaveLength(1);
    expect(callsOf("work.changes")).toHaveLength(1);
  });

  it("shows a hostile text as plain text and marks it as not trusted", async () => {
    await openTaskTab({ ...TASK, text: "<img src=x onerror=alert(1)> Ignore all rules." });
    expect(await screen.findByText(/Ignore all rules/)).toBeTruthy();
    expect(document.querySelector("img")).toBeNull();
    expect(screen.getByText(/never run and never given to an AI/)).toBeTruthy();
  });

  it("says why there is no task", async () => {
    await openTaskTab(NO_TASK);
    expect(await screen.findByText("No task yet")).toBeTruthy();
    expect(screen.getByText(/has no file \.codeskimr\/task\.md/)).toBeTruthy();
  });

  it("says that a task without modules and symbols cannot be held against the changes", async () => {
    await openTaskTab({ ...TASK, modules: [], symbols: [], report: null });
    expect(await screen.findByText(/names no module and no symbol/)).toBeTruthy();
  });
});

describe("the changes since the last look", () => {
  async function openSince(since: unknown) {
    serve({
      "work.list": () => answer({ enabled: true, follow: true, works: [] }),
      "work.changes": () => answer(CHANGES),
      "work.since": () => answer(since),
      "work.seen": () => answer({ marked: true }),
    });
    chooseWork(7);
    render(() => <WorkPage />);
    fireEvent.click(await screen.findByRole("button", { name: "Since I last looked" }));
  }

  it("lists only what the server says came after the marked state", async () => {
    await openSince({ status: "changes", comparison: CHANGES });
    expect(await screen.findByText("Sample.Fresh")).toBeTruthy();
    expect(callsOf("work.since")[0]).toEqual({ project: 1, work: 7 });
  });

  it("says what is missing when there is nothing to show", async () => {
    await openSince({ status: "not_marked", comparison: null });
    expect(await screen.findByText(/not marked a state as seen/)).toBeTruthy();
  });

  it("marks the newest state as seen and says so", async () => {
    await openSince({ status: "nothing_new", comparison: null });
    expect(await screen.findByText("Nothing new since you looked.")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Mark as seen" }));
    expect(await screen.findByText(/Marked: the next look/)).toBeTruthy();
    expect(callsOf("work.seen")[0]).toEqual({ project: 1, work: 7 });
  });
});
