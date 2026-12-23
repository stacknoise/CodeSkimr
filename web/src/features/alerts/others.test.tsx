import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { activeProject, openProject } from "../../shared/project/active";
import { PAGE } from "../instructions/consts";
import { applyRequest, currentPage } from "../instructions/state";
import { OtherProjects } from "./OtherProjects";
import { otherProjectsWaiting, refreshOthers, resetOthers } from "./others";

const run = vi.hoisted(() => vi.fn());
const go = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));
vi.mock("../../app/router", () => ({ navigate: go }));

const ANSWER = {
  projects: [
    { project: 1, name: "open one", waiting: 4 },
    { project: 2, name: "shop <b>x</b>", waiting: 2 },
    { project: 3, name: "api", waiting: 1 },
  ],
};

describe("instructions that wait in other projects", () => {
  beforeEach(() => {
    run.mockReset();
    go.mockReset();
    resetOthers();
    openProject(1);
  });

  it("leaves the open project out and counts the rest together", async () => {
    run.mockResolvedValue(ANSWER);
    await refreshOthers();
    expect(otherProjectsWaiting().map((entry) => entry.project)).toEqual([2, 3]);
    expect(otherProjectsWaiting().map((entry) => entry.waiting)).toEqual([2, 1]);
  });

  it("keeps the last numbers when a read fails", async () => {
    run.mockResolvedValueOnce(ANSWER);
    await refreshOthers();
    run.mockRejectedValueOnce(new Error("down"));
    await refreshOthers();
    expect(otherProjectsWaiting().map((entry) => entry.waiting)).toEqual([2, 1]);
  });

  it("shows the name as text with the number and opens that project on its proposals", async () => {
    run.mockResolvedValue(ANSWER);
    await refreshOthers();
    const view = render(() => (
      <ul>
        <OtherProjects />
      </ul>
    ));
    expect(screen.getByText("shop <b>x</b>")).toBeTruthy();
    expect(view.container.querySelector("b > b")).toBeNull();
    expect(screen.getByText("2 instructions wait for approval in this project")).toBeTruthy();
    fireEvent.click(screen.getAllByRole("button")[0] as HTMLElement);
    expect(go).toHaveBeenCalledWith("/instructions");
    await applyRequest(2);
    expect(currentPage()).toBe(PAGE.review);
    expect(activeProject()).toBe(2);
  });
});
