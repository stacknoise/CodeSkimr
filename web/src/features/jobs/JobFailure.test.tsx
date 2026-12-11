import { fireEvent, render, screen, within } from "@solidjs/testing-library";
import { afterEach, describe, expect, it } from "vitest";
import { answer, serve, useServerSession } from "../../tests/commands";
import { projectRow } from "../../tests/projectRow";
import { refreshProjects } from "../projects/projects";
import { refreshJobs, resetJobs } from "../scan/jobs";
import type { JobInfo } from "../scan/jobs";
import { JobsPanel } from "./JobsPanel";
import { hideJobs, resetJobsPanel, showJobs } from "./store";

useServerSession();

const LEVEL2_FAILED: JobInfo = {
  id: "r9",
  kind: "level2",
  project: 4,
  origin: "browser",
  mode: null,
  status: "failed",
  stage: null,
  language: "csharp",
  done: 0,
  total: 0,
  stage_elapsed_ms: 0,
  started_ms: 1_000,
  updated_ms: 2_000,
  ended_ms: 2_100,
  code: null,
  snapshot: null,
  cancelable: false,
};

const REPORT = {
  last_scan: { level: 2, origin: "browser", at: 1_000, changed_at: 1_000 },
  level2: {
    at: 1_000,
    origin: "browser",
    languages: [
      { language: "csharp", outcome: "failed", code: "RES-601" },
      { language: "rust", outcome: "checked", files: 3 },
    ],
  },
};

afterEach(() => {
  resetJobs();
  resetJobsPanel();
  hideJobs();
});

async function renderFailed(job: JobInfo, report: unknown) {
  serve({
    "jobs.list": () => answer({ schema: 2, jobs: [job] }),
    "projects.list": () => answer([projectRow({ report } as never)]),
  });
  await refreshProjects();
  await refreshJobs();
  render(() => <JobsPanel />);
  showJobs();
  return screen.findByRole("button", { name: "Details" });
}

describe("the details of a failed job", () => {
  it("are closed first and open to the failed languages of the stage 2 report", async () => {
    const button = await renderFailed(LEVEL2_FAILED, REPORT);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(document.querySelector("[data-failure]")).toBeNull();
    fireEvent.click(button);
    const part = document.querySelector("[data-failure]") as HTMLElement;
    expect(within(part).getByText("C#")).toBeTruthy();
    expect(within(part).getByText("RES-601")).toBeTruthy();
    expect(within(part).getByRole("button", { name: /Copy details/ })).toBeTruthy();
    expect(within(part).queryByText("rust")).toBeNull();
    expect(button.textContent).toBe("Hide details");
  });

  it("say where to look when the report does not name the failure", async () => {
    fireEvent.click(await renderFailed(LEVEL2_FAILED, null));
    const part = document.querySelector("[data-failure]") as HTMLElement;
    expect(part.textContent).toMatch(/No details are stored/);
  });

  it("fall back to the code of the job", async () => {
    fireEvent.click(await renderFailed({ ...LEVEL2_FAILED, code: "JOB-102" }, null));
    const part = document.querySelector("[data-failure]") as HTMLElement;
    expect(within(part).getByText("JOB-102")).toBeTruthy();
  });

  it("are not offered for a job that did not fail", async () => {
    serve({
      "jobs.list": () => answer({ schema: 2, jobs: [{ ...LEVEL2_FAILED, status: "finished" }] }),
      "projects.list": () => answer([]),
    });
    await refreshJobs();
    render(() => <JobsPanel />);
    showJobs();
    await screen.findByRole("dialog");
    expect(screen.queryByRole("button", { name: "Details" })).toBeNull();
  });
});
