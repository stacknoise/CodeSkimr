import { fireEvent, render, screen, waitFor, within } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { closeProject, openProject } from "../../shared/project/active";
import { answer, callsOf, serve, useServerSession } from "../../tests/commands";
import { resetWorks } from "./store";
import { WorkScreen } from "./WorkScreen";

useServerSession();

const RUNNING = {
  id: 5,
  name: "agent/example",
  kind: "branch",
  phase: "work",
  updated: 1,
  review: null,
  notable: { high: 2, layer_breaks: 1, changed_again: 3 },
  fork_approximate: false,
};

function serveList() {
  serve({
    "work.list": () => answer({ enabled: true, follow: true, stopped: false, works: [RUNNING] }),
    "work.drop": () => answer({}),
  });
}

beforeEach(() => {
  resetWorks();
  openProject(1);
});

afterEach(() => closeProject(1));

describe("dropping a work", () => {
  it("shows what stands out in a work, counted by the timer", async () => {
    serveList();
    render(() => <WorkScreen />);
    expect(await screen.findByText("2 high open, 1 layer breaks, 3 changed again")).toBeTruthy();
  });

  it("asks first and drops nothing until the person says yes", async () => {
    serveList();
    render(() => <WorkScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Drop" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(callsOf("work.drop")).toEqual([]);
  });

  it("drops the work after the yes", async () => {
    serveList();
    render(() => <WorkScreen />);
    fireEvent.click(await screen.findByRole("button", { name: "Drop" }));
    const dialog = await screen.findByRole("dialog");
    fireEvent.click(within(dialog).getByRole("button", { name: "Drop" }));
    await waitFor(() => expect(callsOf("work.drop")).toEqual([{ project: 1, work: 5 }]));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
